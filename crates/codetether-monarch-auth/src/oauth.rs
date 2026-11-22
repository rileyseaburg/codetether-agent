//! Public-client registration, code exchange, refresh, and best-effort revocation.

use crate::{callback, discovery::{self, AUTHORIZE, REGISTER, RESOURCE, REVOKE, TOKEN}};
use anyhow::{Result, anyhow, ensure};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use url::Url;

// Deliberately no Debug: these records contain bearer and refresh credentials.
#[derive(Serialize, Deserialize)]
pub(crate) struct Credentials {
    pub(crate) client_id: String,
    pub(crate) access_token: String,
    pub(crate) refresh_token: Option<String>,
    pub(crate) expires_at: u64,
    pub(crate) scope: String,
}

pub(crate) fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| anyhow!("System clock is invalid"))?.as_secs())
}

fn valid_secret(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32_768 && value.bytes().all(|b| b.is_ascii_graphic())
}

impl Credentials {
    pub(crate) fn fresh(&self) -> Result<bool> {
        Ok(self.expires_at.saturating_sub(60) > now()?)
    }

    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(valid_secret(&self.client_id) && valid_secret(&self.access_token)
            && self.refresh_token.as_deref().is_none_or(valid_secret), "Invalid Monarch credentials");
        validate_scope(&self.scope, "mcp:read mcp:write")
    }
}

fn validate_scope(scope: &str, allowed: &str) -> Result<()> {
    let scopes: Vec<_> = scope.split_whitespace().collect();
    ensure!(scopes.contains(&"mcp:read") && scopes.iter().all(|s| allowed.split_whitespace().any(|a| a == *s)), "Unexpected Monarch token scope");
    Ok(())
}

#[derive(Deserialize)]
struct Registration {
    client_id: String,
    token_endpoint_auth_method: String,
    redirect_uris: Vec<String>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
    refresh_token: Option<String>,
    scope: Option<String>,
}

fn credentials(response: TokenResponse, client_id: &str, scope: &str, previous_refresh: Option<&str>) -> Result<Credentials> {
    ensure!(response.token_type.eq_ignore_ascii_case("bearer") && response.expires_in > 0, "Unsupported Monarch token response");
    let granted_scope = response.scope.as_deref().unwrap_or(scope);
    validate_scope(granted_scope, scope)?;
    let credentials = Credentials {
        client_id: client_id.into(), access_token: response.access_token,
        refresh_token: response.refresh_token.or_else(|| previous_refresh.map(str::to_owned)),
        expires_at: now()?.checked_add(response.expires_in).ok_or_else(|| anyhow!("Invalid token expiration"))?,
        scope: granted_scope.into(),
    };
    credentials.validate()?;
    Ok(credentials)
}

fn authorization_url(client_id: &str, redirect: &str, scope: &str, state: &str, verifier: &str) -> Result<Url> {
    let mut url = Url::parse(AUTHORIZE).map_err(|_| anyhow!("Invalid authorization endpoint"))?;
    url.query_pairs_mut().extend_pairs([
        ("response_type", "code"), ("client_id", client_id), ("redirect_uri", redirect),
        ("scope", scope), ("state", state), ("resource", RESOURCE),
        ("code_challenge_method", "S256"), ("code_challenge", &callback::challenge(verifier)),
    ]);
    Ok(url)
}

pub(crate) async fn authorize(client: &Client, write: bool) -> Result<Credentials> {
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|_| anyhow!("Could not bind Monarch loopback callback"))?;
    let address = listener.local_addr().map_err(|_| anyhow!("Loopback address unavailable"))?;
    let redirect = format!("http://{address}/callback");
    let scope = if write { "mcp:read mcp:write" } else { "mcp:read" };
    let response = client.post(REGISTER).json(&serde_json::json!({
        "client_name": "CodeTether", "redirect_uris": [&redirect],
        "token_endpoint_auth_method": "none", "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"], "scope": scope,
    })).send().await.map_err(|_| anyhow!("Monarch client registration failed"))?;
    let registration: Registration = discovery::json(response).await?;
    ensure!(valid_secret(&registration.client_id) && registration.token_endpoint_auth_method == "none"
        && registration.redirect_uris == [redirect.clone()], "Invalid Monarch client registration");
    let verifier = callback::random_secret()?;
    let state = callback::random_secret()?;
    let url = authorization_url(&registration.client_id, &redirect, scope, &state, &verifier)?;
    // Intentional CLI-only output, not tracing or a tool result. No token/code
    // or verifier appears in this URL. Never invoke login from an agent tool.
    eprintln!("Open this URL in your browser to connect Monarch:\n{url}");
    let code = callback::receive(listener, &state).await?;
    let response = client.post(TOKEN).form(&[
        ("grant_type", "authorization_code"), ("client_id", &registration.client_id),
        ("code", &code), ("code_verifier", &verifier), ("redirect_uri", &redirect), ("resource", RESOURCE),
    ]).send().await.map_err(|_| anyhow!("Monarch code exchange failed"))?;
    credentials(discovery::json(response).await?, &registration.client_id, scope, None)
}

pub(crate) async fn refresh(client: &Client, old: &Credentials) -> Result<Credentials> {
    refresh_at(client, old, TOKEN).await
}

// Endpoint injection stays private: production callers always use pinned TOKEN.
async fn refresh_at(client: &Client, old: &Credentials, endpoint: &str) -> Result<Credentials> {
    let refresh_token = old.refresh_token.as_deref().ok_or_else(|| anyhow!("Monarch session expired; run codetether login-monarch"))?;
    let response = client.post(endpoint).form(&[
        ("grant_type", "refresh_token"), ("client_id", &old.client_id),
        ("refresh_token", refresh_token), ("resource", RESOURCE),
    ]).send().await.map_err(|_| anyhow!("Monarch token refresh failed; retry or run login-monarch"))?;
    credentials(discovery::json(response).await?, &old.client_id, &old.scope, Some(refresh_token))
}

pub(crate) async fn revoke(credentials: &Credentials) -> Result<()> {
    let failure = || anyhow!("Local Monarch credentials erased; remote revocation failed. Disconnect CodeTether in Monarch settings");
    let client = discovery::client().map_err(|_| failure())?;
    discovery::discover(&client).await.map_err(|_| failure())?;
    let mut failed = false;
    for (token, hint) in [
        (credentials.refresh_token.as_deref(), "refresh_token"),
        (Some(credentials.access_token.as_str()), "access_token"),
    ] {
        let Some(token) = token else { continue; };
        let result = client.post(REVOKE).form(&[
            ("token", token), ("token_type_hint", hint), ("client_id", &credentials.client_id),
        ]).send().await;
        if !matches!(result, Ok(response) if response.status().is_success()) { failed = true; }
    }
    ensure!(!failed, failure());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn authorization_is_read_only_and_resource_bound() {
        let url = authorization_url("client", "http://127.0.0.1:42/callback", "mcp:read", "state", "verifier").unwrap();
        let pairs: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(pairs["scope"], "mcp:read");
        assert_eq!(pairs["resource"], RESOURCE);
        assert_eq!(pairs["code_challenge_method"], "S256");
        assert!(!url.as_str().contains("verifier"));
    }

    #[tokio::test]
    async fn mock_refresh_rotates_preserves_and_rejects_scope_escalation() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/token", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            for body in [
                r#"{"access_token":"new-access","refresh_token":"rotated-refresh","token_type":"Bearer","expires_in":3600}"#,
                r#"{"access_token":"newer-access","token_type":"Bearer","expires_in":3600}"#,
                r#"{"access_token":"bad-access","token_type":"Bearer","expires_in":3600,"scope":"mcp:read mcp:write"}"#,
            ] {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut bytes = Vec::new();
                let mut chunk = [0; 4096];
                loop {
                    let n = stream.read(&mut chunk).await.unwrap();
                    assert!(n > 0);
                    bytes.extend_from_slice(&chunk[..n]);
                    if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                        let header = String::from_utf8_lossy(&bytes[..end]);
                        let length: usize = header.lines().find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length: ").map(str::to_owned)).unwrap().parse().unwrap();
                        if bytes.len() >= end + 4 + length { break; }
                    }
                }
                let request = String::from_utf8(bytes).unwrap();
                assert!(request.contains("grant_type=refresh_token"));
                assert!(request.contains("resource=https%3A%2F%2Fapi.monarch.com%2Fmcp"));
                let reply = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
        });
        let old = Credentials { client_id: "client".into(), access_token: "old".into(), refresh_token: Some("original-refresh".into()), expires_at: 0, scope: "mcp:read".into() };
        let client = Client::builder().no_proxy().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        let rotated = refresh_at(&client, &old, &endpoint).await.unwrap();
        assert_eq!(rotated.refresh_token.as_deref(), Some("rotated-refresh"));
        assert!(rotated.fresh().unwrap());
        let retained = refresh_at(&client, &rotated, &endpoint).await.unwrap();
        assert_eq!(retained.refresh_token.as_deref(), Some("rotated-refresh"));
        assert!(refresh_at(&client, &retained, &endpoint).await.is_err());
        server.await.unwrap();
    }
}