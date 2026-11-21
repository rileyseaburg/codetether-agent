//! Live Google Models API discovery with pagination and header authentication.
//!
//! Availability and token limits come from Google. The built-in catalog only
//! supplies supplemental metadata; errors never silently return a stale list.
use crate::*;
use std::collections::HashSet;
mod metadata;
#[cfg(test)]
mod tests;
mod wire;

impl GoogleProvider {
    pub(crate) async fn discover_models(&self, url: &str) -> Result<Vec<ModelInfo>> {
        self.validate_api_key()?;
        let known = crate::catalog::models();
        let mut models = Vec::new();
        let mut tokens = HashSet::new();
        let mut page_token = String::new();
        loop {
            let mut request = self
                .client
                .get(url)
                .header("x-goog-api-key", &self.api_key)
                .timeout(std::time::Duration::from_secs(3))
                .query(&[("pageSize", "1000")]);
            if !page_token.is_empty() {
                request = request.query(&[("pageToken", &page_token)]);
            }
            let page: wire::Page = request
                .send()
                .await
                .context("Failed to list Google models")?
                .error_for_status()
                .context("Google model discovery rejected")?
                .json()
                .await
                .context("Invalid Google model list response")?;
            models.extend(
                page.models
                    .into_iter()
                    .filter_map(|model| metadata::convert(model, &known)),
            );
            if page.next_page_token.is_empty() {
                break;
            }
            anyhow::ensure!(
                tokens.insert(page.next_page_token.clone()),
                "Google model discovery repeated a page token"
            );
            page_token = page.next_page_token;
        }
        models.sort_by(|a, b| a.id.cmp(&b.id));
        models.dedup_by(|a, b| a.id == b.id);
        Ok(models)
    }
}

// Discovery uses the native endpoint for limits and supported methods. Chat
// requests continue using the existing OpenAI-compatible endpoint; this change
// does not claim support for Interactions-only models or managed agents.
