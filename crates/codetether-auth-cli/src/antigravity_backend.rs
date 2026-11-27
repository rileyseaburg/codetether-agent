//! Vault effects for Antigravity account authentication.
use super::{flow::Host, login};
use anyhow::{Context, Result};
use codetether_provider_gemini_cli::auth::{AntigravityOAuthClient, GeminiCliCredentials};
use codetether_secrets::{ProviderSecrets, SecretsManager};

pub(super) struct Backend<'a>(pub(super) &'a SecretsManager);

impl Host for Backend<'_> {
    async fn load(&mut self) -> Result<ProviderSecrets> {
        self.0
            .read_provider_secrets("gemini-cli")
            .await
            .context("Could not read Antigravity configuration from Vault")
            .map(Option::unwrap_or_default)
    }
    async fn login(&mut self, client: &AntigravityOAuthClient) -> Result<GeminiCliCredentials> {
        login::login(client).await
    }
    async fn save(&mut self, record: ProviderSecrets) -> Result<()> {
        self.0
            .set_provider_secrets("gemini-cli", &record)
            .await
            .map_err(|_| anyhow::anyhow!("Could not store Antigravity credentials in Vault"))
    }
}

#[cfg(test)]
#[path = "antigravity_backend_tests.rs"]
mod tests;
