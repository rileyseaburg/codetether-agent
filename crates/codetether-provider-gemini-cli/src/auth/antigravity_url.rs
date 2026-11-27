//! Build authorization URLs using a single explicitly resolved application.
use super::AntigravityOAuthClient;
use anyhow::Result;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
pub(super) const REDIRECT_URI: &str = "https://antigravity.google/oauth-callback";

impl AntigravityOAuthClient {
    /// Build a PKCE Google sign-in URL using this application's identity.
    ///
    /// # Arguments
    /// * `verifier` - PKCE verifier retained for code exchange.
    /// * `state` - Random state retained by the calling login flow.
    /// # Returns
    /// The Google authorization URL; it never includes the client secret.
    /// # Errors
    /// Returns an error if the authorization endpoint cannot be parsed.
    /// # Examples
    /// ```
    /// use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
    /// let client = AntigravityOAuthClient::new("fixture-id", "fixture-secret").unwrap();
    /// assert!(client.authorization_url("verifier", "state").unwrap().contains("client_id=fixture-id"));
    /// ```
    pub fn authorization_url(&self, verifier: &str, state: &str) -> Result<String> {
        authorization_url_with_client(&self.0, verifier, state)
    }
}

pub(super) fn authorization_url_with_client(
    oauth: &crate::config::OAuthClient,
    verifier: &str,
    state: &str,
) -> Result<String> {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = reqwest::Url::parse(crate::config::OAUTH_AUTH_URL)?;
    url.query_pairs_mut()
        .append_pair("access_type", "offline")
        .append_pair("client_id", &oauth.id)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "consent")
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("response_type", "code")
        .append_pair(
            "scope",
            concat!(
                "https://www.googleapis.com/auth/cloud-platform ",
                "https://www.googleapis.com/auth/userinfo.email ",
                "https://www.googleapis.com/auth/userinfo.profile ",
                "https://www.googleapis.com/auth/cclog ",
                "https://www.googleapis.com/auth/experimentsandconfigs ",
                "https://www.googleapis.com/auth/aicode openid"
            ),
        )
        .append_pair("state", state);
    Ok(url.to_string())
}
