//! OAuth2 credentials, local cache loading, and token refresh matching `gemini-cli`.
use serde::{Deserialize, Serialize};

mod antigravity;
mod load;
mod refresh;
mod token;

pub use antigravity::{
    authorization_url as antigravity_authorization_url, exchange_code as exchange_antigravity_code,
    pkce_pair as antigravity_pkce, prompt_authorization_code, save_jetski,
    state as antigravity_state,
};
pub use load::{
    default_creds_path, load_antigravity_cache, load_from_env_or_cache, load_from_file,
    save_to_file,
};

/// OAuth2 credentials compatible with `~/.gemini/oauth_creds.json`.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::GeminiCliCredentials;
///
/// let creds = GeminiCliCredentials::from_access_token("ya29.test");
/// assert_eq!(creds.access_token.as_deref(), Some("ya29.test"));
/// ```
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct GeminiCliCredentials {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
}

impl GeminiCliCredentials {
    /// Construct credentials carrying only a bearer access token.
    pub fn from_access_token(token: impl Into<String>) -> Self {
        Self {
            access_token: Some(token.into()),
            ..Self::default()
        }
    }

    /// Return `true` when at least an access token or refresh token is present.
    pub fn has_usable_token(&self) -> bool {
        self.access_token
            .as_deref()
            .is_some_and(|t| !t.trim().is_empty())
            || self
                .refresh_token
                .as_deref()
                .is_some_and(|t| !t.trim().is_empty())
    }
}

impl std::fmt::Debug for GeminiCliCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiCliCredentials")
            .field("has_access_token", &self.access_token.is_some())
            .field("has_refresh_token", &self.refresh_token.is_some())
            .field("expiry_date", &self.expiry_date)
            .field("project_id", &self.project_id)
            .finish()
    }
}

#[cfg(test)]
mod antigravity_tests;
