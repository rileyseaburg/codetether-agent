//! Real OAuth/Vault effects with browser consent replaced by a fixture code.
use crate::antigravity::{backend::Backend, flow::Host};
use anyhow::Result;
use codetether_provider_gemini_cli::auth::{AntigravityOAuthClient, GeminiCliCredentials};
use codetether_secrets::ProviderSecrets;

pub(super) struct JourneyHost<'a> {
    pub backend: Backend<'a>,
    pub endpoint: &'a str,
}
impl Host for JourneyHost<'_> {
    async fn load(&mut self) -> Result<ProviderSecrets> {
        self.backend.load().await
    }
    async fn save(&mut self, record: ProviderSecrets) -> Result<()> {
        self.backend.save(record).await
    }
    async fn login(&mut self, client: &AntigravityOAuthClient) -> Result<GeminiCliCredentials> {
        let url = client.authorization_url("verifier", "state")?;
        assert!(url.contains("client_id=vault-client"));
        client
            .exchange_at(&format!("{}/token", self.endpoint), "code", "verifier")
            .await
    }
}
