//! Native Google Antigravity OAuth browser login for the Gemini CLI provider.
use super::GeminiCliCredentials;
use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REDIRECT_URI: &str = "https://antigravity.google/oauth-callback";

#[derive(Deserialize)]
struct ExchangeResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
    token_type: Option<String>,
    scope: Option<String>,
}

#[derive(Serialize)]
struct JetskiToken {
    token: serde_json::Value,
    auth_method: &'static str,
    id_token_email: Option<String>,
}

pub fn state() -> String {
    URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().as_bytes())
}

pub fn pkce_pair() -> (String, String) {
    let verifier = URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().simple().to_string().as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

fn scopes() -> &'static str {
    "https://www.googleapis.com/auth/cloud-platform \
https://www.googleapis.com/auth/userinfo.email \
https://www.googleapis.com/auth/userinfo.profile \
https://www.googleapis.com/auth/cclog \
https://www.googleapis.com/auth/experimentsandconfigs \
https://www.googleapis.com/auth/aicode openid"
}

pub fn authorization_url(verifier: &str, state: &str) -> Result<String> {
    let oauth = crate::config::antigravity_client()?;
    authorization_url_with_client(&oauth, verifier, state)
}

pub(super) fn authorization_url_with_client(
    oauth: &crate::config::OAuthClient,
    verifier: &str,
    state: &str,
) -> Result<String> {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = reqwest::Url::parse(AUTH_URL)?;
    url.query_pairs_mut()
        .append_pair("access_type", "offline")
        .append_pair("client_id", oauth.id.as_str())
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "consent")
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("response_type", "code")
        .append_pair("scope", scopes())
        .append_pair("state", state);
    Ok(url.to_string())
}

pub async fn exchange_code(code: &str, verifier: &str) -> Result<GeminiCliCredentials> {
    let oauth = crate::config::antigravity_client()?;
    let resp = reqwest::Client::new()
        .post(TOKEN_URL)
        .form(&[
            ("client_id", oauth.id.as_str()),
            ("client_secret", oauth.secret.as_str()),
            ("code", code),
            ("code_verifier", verifier),
            ("redirect_uri", REDIRECT_URI),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .context("Failed to exchange Antigravity OAuth code")?
        .error_for_status()
        .context("Antigravity OAuth code exchange rejected")?;
    let parsed: ExchangeResponse = resp.json().await.context("Invalid OAuth token JSON")?;
    Ok(GeminiCliCredentials {
        access_token: Some(parsed.access_token),
        refresh_token: parsed.refresh_token,
        expiry_date: parsed
            .expires_in
            .map(|s| super::super::auth::refresh::now_millis().saturating_add(s * 1000)),
        token_type: parsed.token_type,
        scope: parsed.scope,
        client_id: Some(oauth.id),
        client_secret: Some(oauth.secret),
        ..Default::default()
    })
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
    let token = serde_json::json!({
        "access_token": creds.access_token,
        "refresh_token": creds.refresh_token,
        "token_type": creds.token_type,
        "expires_in": 3600,
    });
    let file = JetskiToken {
        token,
        auth_method: "consumer",
        id_token_email: None,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(&file)?)?;
    Ok(())
}
