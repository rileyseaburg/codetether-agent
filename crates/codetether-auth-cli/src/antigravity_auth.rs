//! CLI entry point for Vault-configured personal Antigravity authentication.
use super::{AntigravityAuthArgs, backend::Backend, flow};
use anyhow::{Context, Result};

pub(crate) async fn authenticate(args: AntigravityAuthArgs) -> Result<()> {
    let manager = codetether_secrets::secrets_manager()
        .context("Initialize Vault before authenticating with Antigravity")?;
    let cache =
        dirs::home_dir().map(|home| home.join(".gemini").join("jetski-standalone-oauth-token"));
    let imported = flow::run(
        args,
        cache.as_deref(),
        |key| std::env::var(key).ok(),
        &mut Backend(manager),
    )
    .await?;
    if imported {
        println!("Imported Antigravity credentials for provider `gemini-cli`");
    } else {
        println!("Gemini CLI / Antigravity credentials stored for provider `gemini-cli`");
    }
    Ok(())
}
