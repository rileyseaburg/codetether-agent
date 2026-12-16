import Foundation
import Security

/// Non-secret account metadata displayed in Settings.
struct OIDCAccount: Codable, Equatable {
    let subject: String
    let username: String?
    let email: String?
    let keyThumbprint: String
}

/// Device-only Keychain storage for the OIDC refresh token and account metadata.
/// Access tokens remain in memory only; nothing is synced to iCloud or stored in UserDefaults.
enum OIDCKeychainStore {
    private static let service = "run.codetether.ios.oidc"

    private static func query(account: String) -> [String: CFTypeRef] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service as CFString,
            kSecAttrAccount as String: account as CFString,
        ]
    }

    static func readRefreshToken() throws -> String? {
        try readData(account: "refresh_token").flatMap { String(data: $0, encoding: .utf8) }
    }

    static func saveRefreshToken(_ token: String) throws {
        try saveData(Data(token.utf8), account: "refresh_token")
    }

    static func readAccount() throws -> OIDCAccount? {
        guard let data = try readData(account: "account") else { return nil }
        return try? JSONDecoder().decode(OIDCAccount.self, from: data)
    }

    static func saveAccount(_ account: OIDCAccount) throws {
        let data = try JSONEncoder().encode(account)
        try saveData(data, account: "account")
    }

    static func clearAll() throws {
        try delete(account: "refresh_token")
        try delete(account: "account")
    }

    private static func readData(account: String) throws -> Data? {
        var req = query(account: account)
        req[kSecReturnData as String] = kCFBooleanTrue
        req[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        let status = SecItemCopyMatching(req as CFDictionary, &result)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess, let data = result as? Data else {
            throw ClientError.keychain(status)
        }
        return data
    }

    private static func saveData(_ data: Data, account: String) throws {
        let attrs: [String: CFTypeRef] = [
            kSecValueData as String: data as CFData,
            kSecAttrAccessible as String: kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
            kSecAttrSynchronizable as String: kCFBooleanFalse,
        ]
        let status = SecItemUpdate(query(account: account) as CFDictionary, attrs as CFDictionary)
        if status == errSecItemNotFound {
            let item = query(account: account).merging(attrs) { _, new in new }
            let added = SecItemAdd(item as CFDictionary, nil)
            guard added == errSecSuccess else { throw ClientError.keychain(added) }
        } else if status != errSecSuccess {
            throw ClientError.keychain(status)
        }
    }

    private static func delete(account: String) throws {
        let status = SecItemDelete(query(account: account) as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw ClientError.keychain(status)
        }
    }
}
