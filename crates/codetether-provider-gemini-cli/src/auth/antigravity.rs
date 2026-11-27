//! Compatibility helpers for environment-configured Antigravity login.
use super::{AntigravityOAuthClient, GeminiCliCredentials};
use anyhow::Result;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

pub fn state() -> String {
    URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().as_bytes())
}

pub fn pkce_pair() -> (String, String) {
    let verifier = URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().simple().to_string().as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

pub fn authorization_url(verifier: &str, state: &str) -> Result<String> {
    AntigravityOAuthClient(crate::config::antigravity_client()?).authorization_url(verifier, state)
}

pub async fn exchange_code(code: &str, verifier: &str) -> Result<GeminiCliCredentials> {
    AntigravityOAuthClient(crate::config::antigravity_client()?)
        .exchange_code(code, verifier)
        .await
}

pub fn prompt_authorization_code() -> Result<String> {
    print!("Paste the Antigravity authorization code: ");
    io::stdout().flush()?;
    let mut code = String::new();
    io::stdin().read_line(&mut code)?;
    let code = code.trim();
    if code.is_empty() {
        anyhow::bail!("Authorization code is required")
    }
    Ok(code.to_string())
}

pub fn save_jetski(path: &std::path::Path, creds: &GeminiCliCredentials) -> Result<()> {
    super::antigravity_cache::save(path, creds)
}
