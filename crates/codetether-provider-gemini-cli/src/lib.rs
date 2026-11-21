//! Google Gemini CLI (Code Assist) provider using the same OAuth plan and
//! request headers as `google-gemini/gemini-cli`.
//!
//! Authenticates via Google OAuth2 (`~/.gemini/oauth_creds.json`, Vault, or
//! `GOOGLE_CLOUD_ACCESS_TOKEN`), discovers or onboards the Code Assist project
//! through `cloudcode-pa.googleapis.com/v1internal`, and sends `GeminiCLI/...`
//! headers on `generateContent` and `streamGenerateContent` requests.
use reqwest::Client;
use std::path::PathBuf;
use tokio::sync::Mutex;

pub mod auth;
pub mod catalog;
pub mod config;
mod construct;
mod discovery;
pub mod headers;
mod provider_impl;
pub mod request;
pub mod response;
pub mod setup;
pub mod stream;
#[cfg(test)]
mod tests;

pub use auth::GeminiCliCredentials;
pub use setup::UserData;

/// Google Gemini CLI (Code Assist) provider with OAuth refresh and project setup.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::{GeminiCliCredentials, GeminiCliProvider};
///
/// let creds = GeminiCliCredentials::from_access_token("ya29.example");
/// let provider = GeminiCliProvider::from_credentials(creds).unwrap();
/// assert!(!format!("{provider:?}").contains("ya29.example"));
/// ```
pub struct GeminiCliProvider {
    pub(crate) client: Client,
    pub(crate) credentials: Mutex<GeminiCliCredentials>,
    pub(crate) credentials_path: Option<PathBuf>,
    pub(crate) user_data: Mutex<Option<UserData>>,
    pub(crate) endpoint: String,
    pub(crate) api_version: String,
    pub(crate) token_url: String,
    pub(crate) session_id: String,
}

impl std::fmt::Debug for GeminiCliProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiCliProvider")
            .field("endpoint", &self.endpoint)
            .field("api_version", &self.api_version)
            .field("credentials", &"[redacted]")
            .finish_non_exhaustive()
    }
}
