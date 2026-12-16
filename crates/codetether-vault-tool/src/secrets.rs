//! Redacted Vault secret operations.
use anyhow::Result;
use codetether_secrets::{ProviderSecrets, SecretsManager};
use codetether_tool_core::ToolResult;
use serde_json::{Value, json};

pub(crate) async fn list(manager: &SecretsManager) -> Result<ToolResult> {
    let providers = manager.list_configured_providers().await?;
    Ok(ToolResult::success(format!("Configured providers: {}", providers.len()))
        .with_metadata("providers", json!(providers)))
}

pub(crate) async fn inspect(manager: &SecretsManager, provider: &str) -> Result<ToolResult> {
    let secret = manager.get_provider_secrets(provider).await?;
    let output = if secret.is_some() {
        "Secret found (values redacted)"
    } else {
        "Secret not found"
    };
    Ok(ToolResult::success(output)
        .with_metadata("provider", json!(provider))
        .with_metadata("secret", json!(secret.as_ref().map(redacted))))
}

pub(crate) async fn put(
    manager: &SecretsManager,
    provider: &str,
    secret: &ProviderSecrets,
) -> Result<ToolResult> {
    manager.set_provider_secrets(provider, secret).await?;
    Ok(ToolResult::success("Vault secret updated").with_metadata("provider", json!(provider)))
}

fn redacted(secret: &ProviderSecrets) -> Value {
    json!({
        "api_key_present": secret.api_key.is_some(),
        "api_key_len": secret.api_key.as_ref().map(String::len),
        "base_url": secret.base_url,
        "organization": secret.organization,
        "header_names": secret.headers.as_ref().map(|h| h.keys().collect::<Vec<_>>()),
        "extra_fields": secret.extra.keys().collect::<Vec<_>>()
    })
}
