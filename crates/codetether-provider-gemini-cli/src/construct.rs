//! Provider constructors and endpoint configuration.
use crate::{GeminiCliCredentials, GeminiCliProvider, config};
use anyhow::Result;
use codetether_provider_core::shared_http;
use std::path::PathBuf;
use tokio::sync::Mutex;
use uuid::Uuid;

impl GeminiCliProvider {
    /// Construct a provider from explicit OAuth or access-token credentials.
    ///
    /// # Errors
    /// Returns an error if the shared HTTP client cannot be initialized.
    pub fn from_credentials(credentials: GeminiCliCredentials) -> Result<Self> {
        Self::with_options(
            credentials,
            None,
            config::resolve_endpoint(),
            config::resolve_api_version(),
            config::OAUTH_TOKEN_URL.to_string(),
        )
    }

    /// Construct a provider from environment variables or `~/.gemini/oauth_creds.json`.
    ///
    /// # Errors
    /// Returns an error when no usable credentials are found or client setup fails.
    pub fn from_env_or_cache() -> Result<Self> {
        let (credentials, path) = crate::auth::load_from_env_or_cache()?;
        Self::with_options(
            credentials,
            path,
            config::resolve_endpoint(),
            config::resolve_api_version(),
            config::OAUTH_TOKEN_URL.to_string(),
        )
    }

    /// Construct a provider with custom endpoints and optional credential file path.
    ///
    /// # Errors
    /// Returns an error if the HTTP client cannot be created.
    pub fn with_options(
        credentials: GeminiCliCredentials,
        credentials_path: Option<PathBuf>,
        endpoint: String,
        api_version: String,
        token_url: String,
    ) -> Result<Self> {
        let client = shared_http::shared_client().clone();
        Ok(Self {
            client,
            credentials: Mutex::new(credentials),
            credentials_path,
            user_data: Mutex::new(None),
            endpoint: endpoint.trim_end_matches('/').to_string(),
            api_version,
            token_url,
            session_id: Uuid::new_v4().to_string(),
        })
    }

    pub(crate) fn method_url(&self, method: &str) -> String {
        format!("{}/{}:{}", self.endpoint, self.api_version, method)
    }

    pub(crate) fn operation_url(&self, name: &str) -> String {
        format!("{}/{}/{}", self.endpoint, self.api_version, name)
    }
}
