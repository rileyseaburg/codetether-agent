import AuthenticationServices
import CryptoKit
import Foundation
import Security
import UIKit

/// Single coordinator for zero-trust Keycloak OIDC + RFC 9449 DPoP authentication.
/// Access tokens live in memory only; refresh tokens live in device-only Keychain.
@MainActor
final class AuthCoordinator: NSObject, ObservableObject {
    static let shared = AuthCoordinator()

    @Published private(set) var account: OIDCAccount?
    @Published private(set) var pendingRemoteRevocation = false

    private var accessToken: String?
    private var accessTokenExpiry: Date = .distantPast
    private var refreshTask: Task<String, Error>?
    private var activeSession: ASWebAuthenticationSession?

    private let httpSession: URLSession = {
        let cfg = URLSessionConfiguration.ephemeral
        cfg.urlCache = nil
        cfg.httpCookieStorage = nil
        cfg.requestCachePolicy = .reloadIgnoringLocalCacheData
        cfg.timeoutIntervalForRequest = 30
        return URLSession(configuration: cfg, delegate: RejectRedirects(), delegateQueue: nil)
    }()

    private override init() {
        super.init()
        account = try? OIDCKeychainStore.readAccount()
    }

    var isSignedIn: Bool {
        account != nil || (try? OIDCKeychainStore.readRefreshToken()) != nil
    }

    /// Purge legacy static bearer tokens from prior versions.
    func purgeLegacyBearerIfPresent() {
        try? TokenStore.remove()
    }

    enum AuthStepError: LocalizedError {
        case step(String)
        var errorDescription: String? {
            switch self { case .step(let msg): return msg }
        }
    }

    private func logStep(_ msg: String) {
        NSLog("[CodeTetherAuth] %@", msg)
    }

    /// Interactive organization sign-in using Keycloak Authorization Code + PKCE S256 + DPoP.
    func signIn() async throws {
        logStep("1. Loading/creating Secure Enclave DPoP key")
        let privateKey = try DPoPKeyPair.loadOrCreatePrivateKey()
        let expectedJKT = try DPoPKeyPair.thumbprint(from: privateKey)

        let codeVerifier = randomBase64URL(byteCount: 32)
        let codeChallenge = Data(SHA256.hash(data: Data(codeVerifier.utf8))).base64URLEncodedString()
        let state = randomBase64URL(byteCount: 24)
        let nonce = randomBase64URL(byteCount: 24)

        var components = URLComponents(url: OIDCConfig.authorizationEndpoint, resolvingAgainstBaseURL: false)!
        components.queryItems = [
            URLQueryItem(name: "client_id", value: OIDCConfig.clientID),
            URLQueryItem(name: "response_type", value: "code"),
            URLQueryItem(name: "redirect_uri", value: OIDCConfig.redirectURI),
            URLQueryItem(name: "scope", value: OIDCConfig.scopes),
            URLQueryItem(name: "state", value: state),
            URLQueryItem(name: "nonce", value: nonce),
            URLQueryItem(name: "code_challenge", value: codeChallenge),
            URLQueryItem(name: "code_challenge_method", value: "S256"),
        ]
        guard let authURL = components.url else { throw AuthStepError.step("Invalid auth URL") }

        logStep("2. Starting ASWebAuthenticationSession")
        let callbackURL = try await runWebAuthSession(url: authURL)
        logStep("3. Received callback scheme=\(callbackURL.scheme ?? "nil") path=\(callbackURL.path)")
        guard let cbComponents = URLComponents(url: callbackURL, resolvingAgainstBaseURL: false),
              cbComponents.scheme?.lowercased() == OIDCConfig.callbackScheme,
              cbComponents.path == OIDCConfig.callbackPath else {
            throw AuthStepError.step("Unexpected callback URL")
        }

        let items = Dictionary(uniqueKeysWithValues: (cbComponents.queryItems ?? []).compactMap { item in
            item.value.map { (item.name, $0) }
        })
        if let err = items["error"] {
            let desc = items["error_description"] ?? ""
            throw AuthStepError.step("Keycloak callback error: \(err) \(desc)")
        }
        guard items["state"] == state, let code = items["code"], !code.isEmpty else {
            throw AuthStepError.step("Callback state/code mismatch")
        }

        logStep("4. Exchanging auth code at token endpoint with DPoP")
        let response = try await exchangeToken(form: [
            "grant_type": "authorization_code",
            "client_id": OIDCConfig.clientID,
            "code": code,
            "redirect_uri": OIDCConfig.redirectURI,
            "code_verifier": codeVerifier,
        ])

        logStep("5. Applying token response (token_type=\(response.token_type))")
        try applyTokenResponse(response, expectedJKT: expectedJKT)
        pendingRemoteRevocation = false
        purgeLegacyBearerIfPresent()
        logStep("6. Sign-in complete")
    }

    /// Return a valid DPoP-bound access token, refreshing atomically if expired.
    func validAccessToken() async throws -> String {
        if let token = accessToken, Date().addingTimeInterval(30) < accessTokenExpiry {
            return token
        }
        if let existing = refreshTask {
            return try await existing.value
        }
        let task = Task<String, Error> { @MainActor in
            defer { self.refreshTask = nil }
            return try await self.performRefresh()
        }
        refreshTask = task
        return try await task.value
    }

    /// Attach `Authorization: DPoP <access_token>` and a fresh per-request `DPoP` proof header.
    func authorize(_ request: URLRequest) async throws -> URLRequest {
        guard let url = request.url else { throw ClientError.invalidResponse }
        let token = try await validAccessToken()
        let method = request.httpMethod ?? "GET"
        let proof = try DPoPKeyPair.makeProof(method: method, url: url, accessToken: token)
        var signed = request
        signed.setValue("DPoP \(token)", forHTTPHeaderField: "Authorization")
        signed.setValue(proof, forHTTPHeaderField: "DPoP")
        return signed
    }

    /// Immediately clear local credentials and attempt remote refresh-token revocation.
    func signOut() async {
        let refreshToken = try? OIDCKeychainStore.readRefreshToken()
        accessToken = nil
        accessTokenExpiry = .distantPast
        refreshTask?.cancel()
        refreshTask = nil
        account = nil
        try? OIDCKeychainStore.clearAll()
        purgeLegacyBearerIfPresent()

        guard let refreshToken, !refreshToken.isEmpty else {
            pendingRemoteRevocation = false
            return
        }
        var request = URLRequest(url: OIDCConfig.revocationEndpoint)
        request.httpMethod = "POST"
        request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        request.httpBody = formEncode([
            "client_id": OIDCConfig.clientID,
            "token": refreshToken,
            "token_type_hint": "refresh_token",
        ])
        if let proof = try? DPoPKeyPair.makeProof(method: "POST", url: OIDCConfig.revocationEndpoint) {
            request.setValue(proof, forHTTPHeaderField: "DPoP")
        }
        do {
            let (_, response) = try await httpSession.data(for: request)
            let code = (response as? HTTPURLResponse)?.statusCode ?? 0
            pendingRemoteRevocation = !(200...299).contains(code)
        } catch {
            pendingRemoteRevocation = true
        }
    }

    // MARK: - Private helpers

    private func performRefresh() async throws -> String {
        guard let refreshToken = try OIDCKeychainStore.readRefreshToken(), !refreshToken.isEmpty else {
            throw ClientError.missingToken
        }
        let privateKey = try DPoPKeyPair.loadOrCreatePrivateKey()
        let expectedJKT = try DPoPKeyPair.thumbprint(from: privateKey)

        do {
            let response = try await exchangeToken(form: [
                "grant_type": "refresh_token",
                "client_id": OIDCConfig.clientID,
                "refresh_token": refreshToken,
            ])
            try applyTokenResponse(response, expectedJKT: expectedJKT)
            guard let token = accessToken else { throw ClientError.unauthorized }
            return token
        } catch ClientError.unauthorized {
            // Refresh token revoked/reused: clear local session and require fresh sign-in.
            accessToken = nil
            accessTokenExpiry = .distantPast
            account = nil
            try? OIDCKeychainStore.clearAll()
            throw ClientError.unauthorized
        }
    }

    private struct TokenResponse: Decodable {
        let access_token: String
        let token_type: String
        let expires_in: Int
        let refresh_token: String?
    }

    private func exchangeToken(form: [String: String], dpopNonce: String? = nil) async throws -> TokenResponse {
        var request = URLRequest(url: OIDCConfig.tokenEndpoint)
        request.httpMethod = "POST"
        request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        let proof = try DPoPKeyPair.makeProof(method: "POST", url: OIDCConfig.tokenEndpoint, nonce: dpopNonce)
        request.setValue(proof, forHTTPHeaderField: "DPoP")
        request.httpBody = formEncode(form)

        let (data, response) = try await httpSession.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw ClientError.invalidResponse }

        // Handle RFC 9449 DPoP-Nonce challenge once.
        if http.statusCode == 400, dpopNonce == nil,
           let nextNonce = http.value(forHTTPHeaderField: "DPoP-Nonce"), !nextNonce.isEmpty {
            return try await exchangeToken(form: form, dpopNonce: nextNonce)
        }
        if http.statusCode == 400 || http.statusCode == 401 {
            let body = (try? JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
            let err = body["error"] as? String ?? "http_\(http.statusCode)"
            let desc = body["error_description"] as? String ?? ""
            logStep("Token endpoint rejected (\(http.statusCode)): \(err) \(desc)")
            throw AuthStepError.step("Token exchange rejected (\(http.statusCode)): \(err) \(desc)")
        }
        guard http.statusCode == 200 else {
            throw ClientError.http(http.statusCode)
        }
        return try JSONDecoder().decode(TokenResponse.self, from: data)
    }

    private func applyTokenResponse(_ response: TokenResponse, expectedJKT: String) throws {
        // Zero-trust requirement: reject Bearer responses; require DPoP-bound tokens.
        guard response.token_type.lowercased() == "dpop" else {
            throw AuthStepError.step("Keycloak returned token_type=\(response.token_type) instead of DPoP (enable OAuth 2.0 DPoP Bound Access Tokens on codetether-ios)")
        }

        let claims = try decodeJWTPayload(response.access_token)
        guard let sub = claims["sub"] as? String, !sub.isEmpty else {
            throw AuthStepError.step("Access token missing sub claim")
        }
        let cnf = claims["cnf"] as? [String: Any]
        guard let boundJKT = cnf?["jkt"] as? String, boundJKT == expectedJKT else {
            throw AuthStepError.step("Access token cnf.jkt mismatch")
        }

        accessToken = response.access_token
        accessTokenExpiry = Date().addingTimeInterval(TimeInterval(max(30, response.expires_in)))

        if let refresh = response.refresh_token, !refresh.isEmpty {
            try OIDCKeychainStore.saveRefreshToken(refresh)
        }

        let updatedAccount = OIDCAccount(
            subject: sub,
            username: claims["preferred_username"] as? String,
            email: claims["email"] as? String,
            keyThumbprint: expectedJKT
        )
        try OIDCKeychainStore.saveAccount(updatedAccount)
        account = updatedAccount
    }

    private func decodeJWTPayload(_ jwt: String) throws -> [String: Any] {
        let parts = jwt.split(separator: ".")
        guard parts.count == 3 else { throw ClientError.invalidResponse }
        var b64 = String(parts[1])
            .replacingOccurrences(of: "-", with: "+")
            .replacingOccurrences(of: "_", with: "/")
        let rem = b64.count % 4
        if rem > 0 { b64 += String(repeating: "=", count: 4 - rem) }
        guard let data = Data(base64Encoded: b64),
              let json = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw ClientError.invalidResponse
        }
        return json
    }

    private func runWebAuthSession(url: URL) async throws -> URL {
        try await withCheckedThrowingContinuation { continuation in
            let handle: (URL?, Error?) -> Void = { callbackURL, error in
                Task { @MainActor in
                    self.activeSession = nil
                    if let callbackURL {
                        self.logStep("WebAuthSession returned callback URL")
                        continuation.resume(returning: callbackURL)
                    } else if let err = error {
                        let ns = err as NSError
                        self.logStep("WebAuthSession error: domain=\(ns.domain) code=\(ns.code) desc=\(ns.localizedDescription)")
                        continuation.resume(throwing: AuthStepError.step("WebAuth error (\(ns.domain) \(ns.code)): \(ns.localizedDescription)"))
                    } else {
                        self.logStep("WebAuthSession ended with neither URL nor error")
                        continuation.resume(throwing: AuthStepError.step("WebAuth session ended unexpectedly"))
                    }
                }
            }
            let session: ASWebAuthenticationSession
            if #available(iOS 17.4, *) {
                let callback = ASWebAuthenticationSession.Callback.customScheme(OIDCConfig.callbackScheme)
                session = ASWebAuthenticationSession(url: url, callback: callback, completionHandler: handle)
            } else {
                session = ASWebAuthenticationSession(
                    url: url,
                    callbackURLScheme: OIDCConfig.callbackScheme,
                    completionHandler: handle
                )
            }
            session.presentationContextProvider = self
            session.prefersEphemeralWebBrowserSession = false
            self.activeSession = session
            let started = session.start()
            self.logStep("WebAuthSession.start() -> \(started)")
            if !started {
                self.activeSession = nil
                continuation.resume(throwing: AuthStepError.step("ASWebAuthenticationSession.start() returned false"))
            }
        }
    }

    private func randomBase64URL(byteCount: Int) -> String {
        var bytes = [UInt8](repeating: 0, count: byteCount)
        _ = SecRandomCopyBytes(kSecRandomDefault, byteCount, &bytes)
        return Data(bytes).base64URLEncodedString()
    }

    private func formEncode(_ params: [String: String]) -> Data {
        var allowed = CharacterSet.urlQueryAllowed
        allowed.remove(charactersIn: "+&=")
        let encoded = params.map { key, value in
            let k = key.addingPercentEncoding(withAllowedCharacters: allowed) ?? key
            let v = value.addingPercentEncoding(withAllowedCharacters: allowed) ?? value
            return "\(k)=\(v)"
        }.joined(separator: "&")
        return Data(encoded.utf8)
    }
}

extension AuthCoordinator: ASWebAuthenticationPresentationContextProviding {
    func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor {
        UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .flatMap { $0.windows }
            .first { $0.isKeyWindow } ?? ASPresentationAnchor()
    }
}
