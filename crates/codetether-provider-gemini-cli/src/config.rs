//! OAuth and Code Assist constants matching Antigravity / `gemini-cli`.

/// Default Code Assist API endpoint used by Antigravity CLI.
pub const CODE_ASSIST_ENDPOINT: &str = "https://daily-cloudcode-pa.googleapis.com";

/// Default Code Assist API version.
pub const CODE_ASSIST_API_VERSION: &str = "v1internal";

/// Google OAuth2 token endpoint used for access-token refresh.
pub const OAUTH_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Google OAuth2 authorization endpoint used for interactive login.
pub const OAUTH_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";

/// Installed-application OAuth Client ID from `google-gemini/gemini-cli`.
pub const OAUTH_CLIENT_ID: &str =
    "REMOVED_OAUTH_APPLICATION_CREDENTIAL";

/// Installed-application OAuth Client Secret from `google-gemini/gemini-cli`.
pub const OAUTH_CLIENT_SECRET: &str = "REMOVED_OAUTH_APPLICATION_CREDENTIAL";

/// OAuth scopes requested by `google-gemini/gemini-cli`.
pub const OAUTH_SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/cloud-platform",
    "https://www.googleapis.com/auth/userinfo.email",
    "https://www.googleapis.com/auth/userinfo.profile",
];

/// Default Antigravity CLI version advertised in the `User-Agent` header.
pub const DEFAULT_CLI_VERSION: &str = "1.5.14";

/// Public OAuth client ID used by Antigravity CLI.
pub const ANTIGRAVITY_CLIENT_ID: &str =
    "REMOVED_OAUTH_APPLICATION_CREDENTIAL";

/// Antigravity OAuth Client Secret.
pub const ANTIGRAVITY_CLIENT_SECRET: &str = "REMOVED_OAUTH_APPLICATION_CREDENTIAL";

/// Resolve the Code Assist endpoint from `CLOUD_CODE_URL`, `CODE_ASSIST_ENDPOINT`, or default.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::config::{CODE_ASSIST_ENDPOINT, resolve_endpoint};
///
/// assert!(!resolve_endpoint().is_empty());
/// assert!(CODE_ASSIST_ENDPOINT.starts_with("https://"));
/// ```
pub fn resolve_endpoint() -> String {
    std::env::var("CLOUD_CODE_URL")
        .or_else(|_| std::env::var("CODE_ASSIST_ENDPOINT"))
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| CODE_ASSIST_ENDPOINT.to_string())
}

/// Resolve the Code Assist API version from `CODE_ASSIST_API_VERSION` or default.
pub fn resolve_api_version() -> String {
    std::env::var("CODE_ASSIST_API_VERSION")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| CODE_ASSIST_API_VERSION.to_string())
}
