//! Execute the native Google Antigravity OAuth login flow.
use super::AntigravityAuthArgs;
use anyhow::{Context, Result};
use codetether_provider_gemini_cli::auth;
use codetether_secrets::{ProviderSecrets, set_provider_secrets};
use serde_json::json;
use std::collections::HashMap;

pub(super) async fn authenticate(args: AntigravityAuthArgs) -> Result<()> {
    if !args.login
        && let Some(home) = dirs::home_dir()
    {
        let path = home.join(".gemini").join("jetski-standalone-oauth-token");
        if let Ok(creds) = auth::load_antigravity_cache(&path) {
            import_credentials(creds, args.project).await?;
            println!("Imported Antigravity credentials for provider `gemini-cli`");
            return Ok(());
        }
    }

    let state = auth::antigravity_state();
    let (verifier, _challenge) = auth::antigravity_pkce();
    let url = auth::antigravity_authorization_url(&verifier, &state)?;
    println!("Antigravity / Gemini OAuth authentication");
    println!("Open this URL and sign in with the Google account you want to use:");
    println!("{url}");
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    let code = auth::prompt_authorization_code()?;
    let creds = auth::exchange_antigravity_code(&code, &verifier).await?;
    import_credentials(creds, args.project).await?;
    println!("Gemini CLI / Antigravity credentials stored for provider `gemini-cli`");
    Ok(())
}

async fn import_credentials(
    creds: auth::GeminiCliCredentials,
    project: Option<String>,
) -> Result<()> {
    let extra = provider_extra(creds, project);
    let secrets = ProviderSecrets {
        extra,
        ..ProviderSecrets::default()
    };
    set_provider_secrets("gemini-cli", &secrets)
        .await
        .context("Failed to store Gemini CLI OAuth credentials in Vault")?;
    Ok(())
}

fn provider_extra(
    creds: auth::GeminiCliCredentials,
    project: Option<String>,
) -> HashMap<String, serde_json::Value> {
    let mut extra = HashMap::new();
    extra.insert("access_token".into(), json!(creds.access_token));
    extra.insert("refresh_token".into(), json!(creds.refresh_token));
    extra.insert("expiry_date".into(), json!(creds.expiry_date));
    extra.insert("token_type".into(), json!(creds.token_type));
    extra.insert("scope".into(), json!(creds.scope));
    extra.insert("client_id".into(), json!(creds.client_id));
    if let Some(p) = project {
        extra.insert("project_id".into(), json!(p));
    }
    extra
}
