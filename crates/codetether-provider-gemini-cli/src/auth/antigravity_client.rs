//! Explicit Antigravity application configuration shared by login and import.
use crate::config::OAuthClient;
use anyhow::{Result, ensure};

/// A configured Antigravity OAuth application, not a user's Google account.
///
/// Load the pair from a trusted secret backend. Both values must belong to
/// the application registered for the Antigravity redirect URI and scopes.
/// Values are intentionally omitted from Debug output.
///
/// # Examples
/// ```
/// use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
/// let client = AntigravityOAuthClient::new("fixture-id", "fixture-secret").unwrap();
/// assert!(!format!("{client:?}").contains("fixture-secret"));
/// ```
pub struct AntigravityOAuthClient(pub(crate) OAuthClient);

impl AntigravityOAuthClient {
    /// Construct an application configuration without reading the environment.
    ///
    /// # Arguments
    /// * `client_id` - Antigravity application's OAuth client ID.
    /// * `client_secret` - Matching application's client secret.
    /// # Returns
    /// A validated pair, with surrounding whitespace removed.
    /// # Errors
    /// Returns a non-disclosing error when either value is empty.
    /// # Examples
    /// ```
    /// use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
    /// assert!(AntigravityOAuthClient::new("", "secret").is_err());
    /// ```
    pub fn new(client_id: &str, client_secret: &str) -> Result<Self> {
        let id = client_id.trim().to_owned();
        let secret = client_secret.trim().to_owned();
        ensure!(
            !id.is_empty() && !secret.is_empty(),
            "Antigravity application configuration requires a matching client_id and client_secret"
        );
        Ok(Self(OAuthClient { id, secret }))
    }
}

impl std::fmt::Debug for AntigravityOAuthClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AntigravityOAuthClient")
            .finish_non_exhaustive()
    }
}
