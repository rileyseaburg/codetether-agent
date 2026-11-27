//! Account authentication orchestration with injectable effects for regression tests.
use super::{AntigravityAuthArgs, cache, config, store};
use anyhow::Result;
use codetether_provider_gemini_cli::auth::{AntigravityOAuthClient, GeminiCliCredentials};
use codetether_secrets::ProviderSecrets;
use std::path::Path;

pub(super) trait Host {
    async fn load(&mut self) -> Result<ProviderSecrets>;
    async fn login(&mut self, client: &AntigravityOAuthClient) -> Result<GeminiCliCredentials>;
    async fn save(&mut self, record: ProviderSecrets) -> Result<()>;
}

pub(super) async fn run(
    args: AntigravityAuthArgs,
    path: Option<&Path>,
    get_env: impl Fn(&str) -> Option<String>,
    host: &mut impl Host,
) -> Result<bool> {
    let stored = host.load().await?;
    let client = config::resolve(&stored, get_env)?;
    let imported = if args.login {
        None
    } else {
        cache::load(path, &client)?
    };
    let did_import = imported.is_some();
    let creds = match imported {
        Some(creds) => creds,
        None => host.login(&client).await?,
    };
    host.save(store::merge(stored, creds, args.project)).await?;
    Ok(did_import)
}

#[cfg(test)]
#[path = "antigravity_flow_tests.rs"]
mod tests;
