//! Attribution diagnostic: does the advertised client version gate GPT-6.3 Astra?
//!
//! Queries `/models` with the previous pin and with the current pin, in this
//! process, and prints counts and booleans only.
use anyhow::Result;
use codetether_codex_transport::endpoints::{CHATGPT_CODEX_API_URL, CHATGPT_CODEX_CLIENT_VERSION};
use codetether_provider_core::codex::model_discovery::parse_models;
use codetether_secrets::{ProviderSecrets, SecretsManager};

/// Print whether `/models` lists the model under each client version.
pub async fn report(manager: &SecretsManager, provider_id: &str) -> Result<()> {
    // The provider's earlier call refreshed the stored token if it needed to.
    let secrets = manager
        .get_provider_secrets(provider_id)
        .await?
        .expect("Vault record is still present");
    let Some((token, account)) = oauth_fields(&secrets) else {
        println!("version probe skipped: no access token or account id stored");
        return Ok(());
    };
    let client = codetether_provider_core::shared_http::shared_client().clone();
    for version in [super::PREVIOUS_PIN, CHATGPT_CODEX_CLIENT_VERSION] {
        match probe(&client, &token, &account, version).await {
            Ok((count, found)) => println!(
                "version={version}: {count} models listed; {} present: {found}",
                super::MODEL
            ),
            Err(error) => println!("version={version}: /models probe failed: {error}"),
        }
    }
    Ok(())
}

fn oauth_fields(secrets: &ProviderSecrets) -> Option<(String, String)> {
    let field = |key: &str| {
        secrets
            .extra
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    };
    let account = field("chatgpt_account_id").or_else(|| secrets.organization.clone())?;
    Some((field("access_token")?, account))
}

async fn probe(
    client: &reqwest::Client,
    token: &str,
    account: &str,
    version: &str,
) -> Result<(usize, bool)> {
    let url = format!("{CHATGPT_CODEX_API_URL}/models?client_version={version}");
    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {token}"))
        .header("chatgpt-account-id", account)
        .header("version", version)
        .header("originator", "codex_cli_rs")
        .send()
        .await?;
    let status = response.status();
    let body = response.bytes().await?;
    if !status.is_success() {
        anyhow::bail!("ChatGPT Codex /models returned HTTP {status}");
    }
    let models = parse_models(&body)?;
    let found = models.iter().any(|model| model.slug == super::MODEL);
    Ok((models.len(), found))
}
