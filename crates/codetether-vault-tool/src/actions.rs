//! Redacted action dispatch through a SPIFFE-authenticated secrets manager.
use crate::{identity, params::Params, secrets};
use anyhow::{Context, Result};
use codetether_secrets::SecretsManager;
use codetether_tool_core::ToolResult;

pub(crate) async fn execute(params: Params) -> Result<ToolResult> {
    let auth = codetether_secrets::spiffe::configured()?
        .context("Vault tool requires VAULT_AUTH_METHOD=spiffe")?;
    let manager = SecretsManager::from_spiffe(
        auth,
        std::env::var("VAULT_MOUNT").ok(),
        std::env::var("VAULT_SECRETS_PATH").ok(),
    )
    .await?;
    dispatch(&manager, params).await
}

async fn dispatch(manager: &SecretsManager, params: Params) -> Result<ToolResult> {
    match params.action.as_str() {
        "status" => identity::status(manager),
        "list" => secrets::list(manager).await,
        "inspect" => secrets::inspect(
            manager,
            params.provider.as_deref().expect("validated provider"),
        )
        .await,
        "put" => secrets::put(
            manager,
            params.provider.as_deref().expect("validated provider"),
            &params.secrets,
        )
        .await,
        _ => unreachable!(),
    }
}
