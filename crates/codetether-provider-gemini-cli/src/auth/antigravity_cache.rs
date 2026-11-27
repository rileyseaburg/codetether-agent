//! Read and write the native jetski cache; application configuration is injected.
use super::{AntigravityOAuthClient, GeminiCliCredentials};
use anyhow::{Result, ensure};
use std::path::Path;

impl AntigravityOAuthClient {
    /// Import a native cache with this Antigravity application's refresh identity.
    ///
    /// # Arguments
    /// * `path` - The user's `jetski-standalone-oauth-token` file.
    /// # Returns
    /// Cached tokens paired with this application's credentials.
    /// # Errors
    /// Returns file/JSON errors or an error when there are no usable tokens.
    /// # Examples
    /// ```no_run
    /// use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
    /// let client = AntigravityOAuthClient::new("configured-id", "configured-secret").unwrap();
    /// let creds = client.load_cache(std::path::Path::new("jetski-standalone-oauth-token")).unwrap();
    /// assert!(creds.has_usable_token());
    /// ```
    pub fn load_cache(&self, path: &Path) -> Result<GeminiCliCredentials> {
        #[derive(serde::Deserialize)]
        struct Cache {
            token: GeminiCliCredentials,
        }
        let raw = std::fs::read(path)?;
        let mut creds: GeminiCliCredentials = serde_json::from_slice::<Cache>(&raw)
            .map_err(|_| anyhow::anyhow!("Invalid Antigravity cache JSON"))?
            .token;

        ensure!(
            creds.has_usable_token(),
            "Antigravity cache has no usable token"
        );
        ensure!(
            creds.client_id.as_deref().is_none_or(|id| id == self.0.id),
            "Antigravity cache belongs to a different OAuth application"
        );
        // A relative expires_in does not establish freshness when importing an old file.
        // Refresh unknown-age tokens rather than extending their lifetime at each read.
        creds.expiry_date.get_or_insert(0);
        creds.client_id = Some(self.0.id.clone());
        creds.client_secret = Some(self.0.secret.clone());
        Ok(creds)
    }
}

pub(super) fn save(path: &Path, creds: &GeminiCliCredentials) -> Result<()> {
    let file = serde_json::json!({
        "token": {"access_token": creds.access_token, "refresh_token": creds.refresh_token,
            "token_type": creds.token_type, "expires_in": 3600, "expiry_date": creds.expiry_date},
        "auth_method": "consumer", "id_token_email": null,
    });
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(&file)?)?;
    Ok(())
}
