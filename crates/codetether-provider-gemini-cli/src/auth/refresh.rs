//! Refresh OAuth2 access tokens against Google's token endpoint.
use super::GeminiCliCredentials;
use crate::config;
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Deserialize)]
struct RefreshResponse {
    access_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    token_type: Option<String>,
    #[serde(default)]
    scope: Option<String>,
}

pub(crate) fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub(crate) async fn refresh_access_token(
    client: &Client,
    token_url: &str,
    creds: &mut GeminiCliCredentials,
) -> Result<String> {
    let refresh_token = creds
        .refresh_token
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .context("Gemini CLI access token expired and no refresh_token is available")?;
    let client_id = creds
        .client_id
        .as_deref()
        .unwrap_or(config::OAUTH_CLIENT_ID);
    let mut form = vec![
        ("client_id", client_id),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];
    if client_id == crate::config::ANTIGRAVITY_CLIENT_ID {
        form.push(("client_secret", crate::config::ANTIGRAVITY_CLIENT_SECRET));
    } else {
        let client_secret = creds
            .client_secret
            .as_deref()
            .unwrap_or(config::OAUTH_CLIENT_SECRET);
        form.push(("client_secret", client_secret));
    }
    let resp = client
        .post(token_url)
        .form(&form)
        .send()
        .await
        .context("Failed to contact Google OAuth token endpoint")?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("Google OAuth token refresh failed ({status}): {text}");
    }
    let parsed: RefreshResponse =
        serde_json::from_str(&text).context("Invalid Google OAuth token refresh JSON")?;
    let expires_in = parsed.expires_in.unwrap_or(3600);
    creds.access_token = Some(parsed.access_token.clone());
    creds.expiry_date = Some(now_millis().saturating_add(expires_in.saturating_mul(1000)));
    if let Some(tt) = parsed.token_type {
        creds.token_type = Some(tt);
    }
    if let Some(sc) = parsed.scope {
        creds.scope = Some(sc);
    }
    Ok(parsed.access_token)
}
