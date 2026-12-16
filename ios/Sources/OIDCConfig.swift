import Foundation

/// Fixed Keycloak OIDC configuration for the `quantum-forge` realm.
/// Public native client (no client secret); uses PKCE S256 and RFC 9449 DPoP.
enum OIDCConfig {
    static let issuer = "https://auth.quantum-forge.io/realms/quantum-forge"
    static let authorizationEndpoint = URL(string: "\(issuer)/protocol/openid-connect/auth")!
    static let tokenEndpoint = URL(string: "\(issuer)/protocol/openid-connect/token")!
    static let revocationEndpoint = URL(string: "\(issuer)/protocol/openid-connect/revoke")!
    static let clientID = "codetether-ios"
    static let callbackScheme = "run.codetether.ios"
    static let callbackPath = "/auth/callback"
    static let redirectURI = "\(callbackScheme):\(callbackPath)"
    static let scopes = "openid profile email offline_access"
}
