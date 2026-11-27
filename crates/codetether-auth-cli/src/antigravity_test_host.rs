//! In-memory effects for account-flow tests; no Google or Vault requests.
use super::{AntigravityAuthArgs, flow::Host};
use anyhow::{Result, ensure};
use codetether_provider_gemini_cli::auth::{AntigravityOAuthClient, GeminiCliCredentials};
use codetether_secrets::ProviderSecrets;
use serde_json::json;

#[derive(Default)]
pub(super) struct MemoryHost {
    pub record: ProviderSecrets,
    pub logins: usize,
    pub writes: usize,
    pub fail_read: bool,
    pub fail_write: bool,
}
pub(super) fn args(login: bool) -> AntigravityAuthArgs {
    AntigravityAuthArgs {
        project: None,
        login,
    }
}
impl MemoryHost {
    pub fn configured() -> Self {
        let mut host = Self::default();
        let config = json!({
            "antigravity_oauth": {"client_id": "vault-client", "client_secret": "vault-secret"},
            "project_id": "existing-project", "unrelated": 42
        });
        host.record.extra = serde_json::from_value(config).unwrap();
        host
    }
}
impl Host for MemoryHost {
    async fn load(&mut self) -> Result<ProviderSecrets> {
        ensure!(!self.fail_read, "Vault read denied");
        Ok(self.record.clone())
    }
    async fn login(&mut self, client: &AntigravityOAuthClient) -> Result<GeminiCliCredentials> {
        self.logins += 1;
        let url = client.authorization_url("v", "s")?;
        assert!(url.contains("client_id=vault-client"));
        let grant = r#"{"access_token":"login-access","refresh_token":"login-refresh","client_id":"vault-client","client_secret":"vault-secret"}"#;
        Ok(serde_json::from_str(grant)?)
    }
    async fn save(&mut self, record: ProviderSecrets) -> Result<()> {
        ensure!(!self.fail_write, "Vault write denied");
        self.writes += 1;
        self.record = record;
        Ok(())
    }
}
