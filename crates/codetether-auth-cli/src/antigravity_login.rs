//! Interactive Antigravity consent using an already resolved OAuth application.
use anyhow::Result;
use codetether_provider_gemini_cli::auth::{self, AntigravityOAuthClient, GeminiCliCredentials};

pub(super) async fn login(client: &AntigravityOAuthClient) -> Result<GeminiCliCredentials> {
    let state = auth::antigravity_state();
    let (verifier, _) = auth::antigravity_pkce();
    let url = client.authorization_url(&verifier, &state)?;
    println!("Antigravity / Gemini OAuth authentication");
    println!("Open this URL and sign in with your Google account:");
    println!("{url}");
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    let code = auth::prompt_authorization_code()?;
    client.exchange_code(&code, &verifier).await
}
