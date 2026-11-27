//! Serializable user grant and the OAuth application needed to refresh it.
use serde::{Deserialize, Serialize};

/// OAuth2 credentials compatible with `~/.gemini/oauth_creds.json`.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::GeminiCliCredentials;
/// let creds = GeminiCliCredentials::from_access_token("ya29.test");
/// assert_eq!(creds.access_token.as_deref(), Some("ya29.test"));
/// ```
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct GeminiCliCredentials {
    /// Bearer token used for API requests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    /// User grant used to obtain new access tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// Absolute access-token expiry in Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<u64>,
    /// OAuth token type, normally Bearer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_type: Option<String>,
    /// Scopes returned by the OAuth server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Optional explicitly selected Cloud project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// OAuth application that issued the user grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Matching application secret; store only in the credential backend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
}
