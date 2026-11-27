//! Exchange Antigravity codes without resolving a different OAuth application.
use super::{AntigravityOAuthClient, GeminiCliCredentials, antigravity_url::REDIRECT_URI};
use anyhow::{Context, Result};

impl AntigravityOAuthClient {
    /// Exchange a user-approved code with the same client used for authorization.
    ///
    /// # Arguments
    /// * `code` - Code returned by Google's consent flow.
    /// * `verifier` - PKCE verifier used to generate the authorization URL.
    /// # Returns
    /// Account tokens together with their matching OAuth application pair.
    /// # Errors
    /// Returns transport, rejected-code, or invalid-response errors.
    /// # Examples
    /// ```no_run
    /// # async fn example() -> anyhow::Result<()> {
    /// use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
    /// let client = AntigravityOAuthClient::new("configured-id", "configured-secret")?;
    /// let credentials = client.exchange_code("user-approved-code", "verifier").await?;
    /// assert!(credentials.has_usable_token());
    /// # Ok(()) }
    /// ```
    pub async fn exchange_code(&self, code: &str, verifier: &str) -> Result<GeminiCliCredentials> {
        self.exchange_at(crate::config::OAUTH_TOKEN_URL, code, verifier)
            .await
    }

    /// Exchange a code against an explicitly trusted OAuth endpoint.
    ///
    /// Never use an untrusted URL: the request contains application and user credentials.
    /// # Arguments
    /// * `url` - Trusted token endpoint; normal login uses [`Self::exchange_code`].
    /// * `code` - User-approved authorization code.
    /// * `verifier` - Original PKCE verifier.
    /// # Returns
    /// Account tokens and this application's matching client pair.
    /// # Errors
    /// Returns transport, rejected-code, or invalid-response errors.
    /// # Examples
    /// See [`Self::exchange_code`] for the normal Google flow.
    pub async fn exchange_at(
        &self,
        url: &str,
        code: &str,
        verifier: &str,
    ) -> Result<GeminiCliCredentials> {
        let response = reqwest::Client::new()
            .post(url)
            .form(&[
                ("client_id", self.0.id.as_str()),
                ("client_secret", self.0.secret.as_str()),
                ("code", code),
                ("code_verifier", verifier),
                ("redirect_uri", REDIRECT_URI),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .await
            .context("Failed to exchange Antigravity OAuth code")?
            .error_for_status()
            .context("Antigravity OAuth code exchange rejected")?;
        let parsed: super::antigravity_response::ExchangeResponse =
            response.json().await.context("Invalid OAuth token JSON")?;
        parsed.credentials(&self.0)
    }
}
