import CryptoKit
import Foundation
import Security

/// Device-bound P-256 key pair stored in Secure Enclave on physical iPhones
/// (non-exportable, never synced to iCloud). Simulator uses a test-only
/// device-local Keychain key.
enum DPoPKeyPair {
    private static let keyTag = Data("run.codetether.ios.dpop.p256".utf8)

    struct PublicJWK: Encodable {
        let crv: String
        let kty: String
        let x: String
        let y: String
    }

    /// Load the existing device private key or generate a new non-exportable P-256 key.
    static func loadOrCreatePrivateKey() throws -> SecKey {
        if let existing = try loadPrivateKey() {
            return existing
        }
        return try createPrivateKey()
    }

    static func deletePrivateKey() {
        let query: [String: Any] = [
            kSecClass as String: kSecClassKey,
            kSecAttrApplicationTag as String: keyTag,
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom,
        ]
        SecItemDelete(query as CFDictionary)
    }

    private static func loadPrivateKey() throws -> SecKey? {
        let query: [String: Any] = [
            kSecClass as String: kSecClassKey,
            kSecAttrApplicationTag as String: keyTag,
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom,
            kSecReturnRef as String: true,
        ]
        var item: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &item)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess, let ref = item else {
            throw ClientError.keychain(status)
        }
        return (ref as! SecKey)
    }

    private static func createPrivateKey() throws -> SecKey {
        var accessError: Unmanaged<CFError>?
        #if targetEnvironment(simulator)
        let flags: SecAccessControlCreateFlags = []
        #else
        let flags: SecAccessControlCreateFlags = [.privateKeyUsage]
        #endif
        guard let access = SecAccessControlCreateWithFlags(
            kCFAllocatorDefault,
            kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
            flags,
            &accessError
        ) else {
            throw ClientError.keychain(errSecParam)
        }

        var privateAttrs: [String: Any] = [
            kSecAttrIsPermanent as String: true,
            kSecAttrApplicationTag as String: keyTag,
            kSecAttrAccessControl as String: access,
        ]
        #if targetEnvironment(simulator)
        privateAttrs[kSecAttrSynchronizable as String] = false
        #endif

        var attributes: [String: Any] = [
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom,
            kSecAttrKeySizeInBits as String: 256,
            kSecPrivateKeyAttrs as String: privateAttrs,
        ]
        #if !targetEnvironment(simulator)
        attributes[kSecAttrTokenID as String] = kSecAttrTokenIDSecureEnclave
        #endif

        var error: Unmanaged<CFError>?
        guard let key = SecKeyCreateRandomKey(attributes as CFDictionary, &error) else {
            if let cfErr = error?.takeRetainedValue() {
                throw cfErr as Error
            }
            throw ClientError.keychain(errSecAuthFailed)
        }
        return key
    }

    /// Export the public key coordinates as a canonical P-256 JWK.
    static func publicJWK(from privateKey: SecKey) throws -> PublicJWK {
        guard let publicKey = SecKeyCopyPublicKey(privateKey) else {
            throw ClientError.keychain(errSecInternalError)
        }
        var error: Unmanaged<CFError>?
        guard let data = SecKeyCopyExternalRepresentation(publicKey, &error) as Data?,
              data.count == 65, data[0] == 0x04 else {
            throw ClientError.invalidResponse
        }
        let x = data[1..<33].base64URLEncodedString()
        let y = data[33..<65].base64URLEncodedString()
        return PublicJWK(crv: "P-256", kty: "EC", x: x, y: y)
    }

    /// RFC 7638 SHA-256 thumbprint of the device's public JWK.
    static func thumbprint(from privateKey: SecKey) throws -> String {
        let jwk = try publicJWK(from: privateKey)
        let canonical = "{\"crv\":\"\(jwk.crv)\",\"kty\":\"\(jwk.kty)\",\"x\":\"\(jwk.x)\",\"y\":\"\(jwk.y)\"}"
        let digest = SHA256.hash(data: Data(canonical.utf8))
        return Data(digest).base64URLEncodedString()
    }

    /// Create a fresh RFC 9449 DPoP proof JWT signed with ES256 by the device key.
    static func makeProof(
        method: String,
        url: URL,
        accessToken: String? = nil,
        nonce: String? = nil
    ) throws -> String {
        let privateKey = try loadOrCreatePrivateKey()
        let jwk = try publicJWK(from: privateKey)

        struct Header: Encodable {
            let typ = "dpop+jwt"
            let alg = "ES256"
            let jwk: PublicJWK
        }
        struct Payload: Encodable {
            let jti: String
            let htm: String
            let htu: String
            let iat: Int
            let ath: String?
            let nonce: String?
        }

        let ath: String? = accessToken.map { token in
            let digest = SHA256.hash(data: Data(token.utf8))
            return Data(digest).base64URLEncodedString()
        }

        let headerData = try JSONEncoder().encode(Header(jwk: jwk))
        let payloadData = try JSONEncoder().encode(Payload(
            jti: UUID().uuidString.lowercased(),
            htm: method.uppercased(),
            htu: canonicalHTU(from: url),
            iat: Int(Date().timeIntervalSince1970),
            ath: ath,
            nonce: nonce
        ))

        let signingInput = "\(headerData.base64URLEncodedString()).\(payloadData.base64URLEncodedString())"
        let signature = try signES256(Data(signingInput.utf8), with: privateKey)
        return "\(signingInput).\(signature.base64URLEncodedString())"
    }

    /// Strip query and fragment and normalize `wss` -> `https` per RFC 9449 Section 4.2.
    static func canonicalHTU(from url: URL) -> String {
        guard var components = URLComponents(url: url, resolvingAgainstBaseURL: true) else {
            return url.absoluteString
        }
        if components.scheme?.lowercased() == "wss" {
            components.scheme = "https"
        }
        components.query = nil
        components.fragment = nil
        return components.string ?? url.absoluteString
    }

    private static func signES256(_ message: Data, with privateKey: SecKey) throws -> Data {
        var error: Unmanaged<CFError>?
        guard let der = SecKeyCreateSignature(
            privateKey,
            .ecdsaSignatureMessageX962SHA256,
            message as CFData,
            &error
        ) as Data? else {
            throw ClientError.keychain(errSecAuthFailed)
        }
        return try derToRawP1363(der)
    }

    /// Convert ASN.1 DER-encoded ECDSA signature to 64-byte raw `r || s` (IEEE P1363).
    private static func derToRawP1363(_ der: Data) throws -> Data {
        let bytes = [UInt8](der)
        guard bytes.count >= 8, bytes[0] == 0x30 else { throw ClientError.invalidResponse }
        var idx = 2
        if bytes[1] & 0x80 != 0 {
            let lenBytes = Int(bytes[1] & 0x7f)
            idx = 2 + lenBytes
        }
        guard idx < bytes.count, bytes[idx] == 0x02 else { throw ClientError.invalidResponse }
        idx += 1
        let rLen = Int(bytes[idx]); idx += 1
        guard idx + rLen <= bytes.count else { throw ClientError.invalidResponse }
        let rSlice = Array(bytes[idx..<(idx + rLen)])
        idx += rLen
        guard idx < bytes.count, bytes[idx] == 0x02 else { throw ClientError.invalidResponse }
        idx += 1
        let sLen = Int(bytes[idx]); idx += 1
        guard idx + sLen <= bytes.count else { throw ClientError.invalidResponse }
        let sSlice = Array(bytes[idx..<(idx + sLen)])

        func pad32(_ slice: [UInt8]) -> [UInt8] {
            var trimmed = slice
            while trimmed.count > 32 && trimmed.first == 0 { trimmed.removeFirst() }
            if trimmed.count < 32 {
                return Array(repeating: 0, count: 32 - trimmed.count) + trimmed
            }
            return Array(trimmed.suffix(32))
        }
        return Data(pad32(rSlice) + pad32(sSlice))
    }
}

extension Data {
    func base64URLEncodedString() -> String {
        base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}
