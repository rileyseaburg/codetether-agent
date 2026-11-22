//! Load and persist Gemini CLI OAuth credentials from env or `~/.gemini/oauth_creds.json`.
use super::GeminiCliCredentials;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Return the default `~/.gemini/oauth_creds.json` path used by `gemini-cli`.
pub fn default_creds_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("GEMINI_CLI_OAUTH_CREDS_PATH") {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    dirs::home_dir().map(|home| home.join(".gemini").join("oauth_creds.json"))
}

/// Load credentials from a JSON file on disk.
///
/// # Errors
/// Returns an error if the file cannot be read, parsed, or lacks tokens.
pub fn load_from_file(path: &Path) -> Result<GeminiCliCredentials> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read Gemini CLI creds at {}", path.display()))?;
    let creds: GeminiCliCredentials = serde_json::from_str(&raw)
        .with_context(|| format!("Invalid JSON in Gemini CLI creds at {}", path.display()))?;
    if !creds.has_usable_token() {
        anyhow::bail!("No access_token or refresh_token in {}", path.display());
    }
    Ok(creds)
}

/// Persist refreshed credentials back to disk.
///
/// # Errors
/// Returns an error if parent directories or the file cannot be written.
pub fn save_to_file(path: &Path, creds: &GeminiCliCredentials) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "jetski-standalone-oauth-token")
    {
        serde_json::json!({
            "token": {
                "access_token": creds.access_token,
                "refresh_token": creds.refresh_token,
                "expires_in": 3600,
                "token_type": creds.token_type,
            },
            "auth_method": "consumer",
            "id_token_email": null,
            "writer_id": null,
        })
    } else {
        serde_json::to_value(creds)?
    };
    let body = serde_json::to_string_pretty(&body)?;
    std::fs::write(path, body)?;
    Ok(())
}

/// Resolve credentials using `gemini-cli` precedence:
/// 1. `GOOGLE_GENAI_USE_GCA` + `GOOGLE_CLOUD_ACCESS_TOKEN` (or `GEMINI_CLI_ACCESS_TOKEN`)
/// 2. `~/.gemini/oauth_creds.json` (or `GEMINI_CLI_OAUTH_CREDS_PATH`)
///
/// # Errors
/// Returns an error when neither env tokens nor a valid creds file exist.
pub fn load_from_env_or_cache() -> Result<(GeminiCliCredentials, Option<PathBuf>)> {
    if std::env::var("GOOGLE_GENAI_USE_GCA").is_ok()
        && let Ok(token) = std::env::var("GOOGLE_CLOUD_ACCESS_TOKEN")
        && !token.trim().is_empty()
    {
        return Ok((GeminiCliCredentials::from_access_token(token), None));
    }
    if let Ok(token) = std::env::var("GEMINI_CLI_ACCESS_TOKEN")
        && !token.trim().is_empty()
    {
        return Ok((GeminiCliCredentials::from_access_token(token), None));
    }
    if let Some(home) = dirs::home_dir() {
        let antigravity_path = home.join(".gemini").join("jetski-standalone-oauth-token");
        if antigravity_path.is_file() {
            return Ok((
                load_antigravity_cache(&antigravity_path)?,
                Some(antigravity_path),
            ));
        }
    }
    let path = default_creds_path().context("Could not determine home directory")?;
    let creds = load_from_file(&path)?;
    Ok((creds, Some(path)))
}

/// Load OAuth credentials from Antigravity's jetski token cache.
///
/// # Errors
/// Returns an error if the cache cannot be read or contains no usable token.
pub fn load_antigravity_cache(path: &Path) -> Result<GeminiCliCredentials> {
    #[derive(serde::Deserialize)]
    struct Cache {
        token: Token,
    }
    #[derive(serde::Deserialize)]
    struct Token {
        access_token: Option<String>,
        refresh_token: Option<String>,
        expires_in: Option<u64>,
        token_type: Option<String>,
    }

    let raw = std::fs::read_to_string(path)?;
    let cache: Cache = serde_json::from_str(&raw)?;
    let oauth = crate::config::antigravity_client()?;
    let creds = GeminiCliCredentials {
        access_token: cache.token.access_token,
        refresh_token: cache.token.refresh_token,
        expiry_date: cache
            .token
            .expires_in
            .map(|secs| super::refresh::now_millis().saturating_add(secs * 1000)),
        token_type: cache.token.token_type,
        client_id: Some(oauth.id),
        client_secret: Some(oauth.secret),
        ..Default::default()
    };
    if !creds.has_usable_token() {
        anyhow::bail!("Antigravity cache has no usable token")
    }
    Ok(creds)
}
