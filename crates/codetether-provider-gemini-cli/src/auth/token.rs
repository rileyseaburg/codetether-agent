//! Cached bearer token retrieval with automatic refresh before expiry.
use super::refresh::{now_millis, refresh_access_token};
use crate::GeminiCliProvider;
use anyhow::Result;

const REFRESH_BUFFER_MS: u64 = 5 * 60 * 1000;

impl GeminiCliProvider {
    pub(crate) async fn valid_access_token(&self) -> Result<String> {
        let mut creds = self.credentials.lock().await;
        let now = now_millis();
        let needs_refresh = match (&creds.access_token, creds.expiry_date) {
            (Some(tok), Some(exp)) if !tok.trim().is_empty() => {
                now.saturating_add(REFRESH_BUFFER_MS) >= exp
            }
            (Some(tok), None) if !tok.trim().is_empty() => false,
            _ => true,
        };
        if !needs_refresh && let Some(tok) = creds.access_token.clone() {
            return Ok(tok);
        }
        let token = refresh_access_token(&self.client, &self.token_url, &mut creds).await?;
        if let Some(path) = &self.credentials_path
            && let Err(err) = super::save_to_file(path, &creds)
        {
            tracing::warn!(path = %path.display(), error = %err, "Failed to persist refreshed Gemini CLI OAuth token");
        }
        Ok(token)
    }
}
