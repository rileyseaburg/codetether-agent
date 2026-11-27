//! Distinguish an absent cache from a broken cache during account import.
use anyhow::{Context, Result};
use codetether_provider_gemini_cli::auth::{AntigravityOAuthClient, GeminiCliCredentials};
use std::path::Path;

pub(super) fn load(
    path: Option<&Path>,
    client: &AntigravityOAuthClient,
) -> Result<Option<GeminiCliCredentials>> {
    let Some(path) = path else {
        return Ok(None);
    };
    if !path
        .try_exists()
        .context("Could not inspect Antigravity cache")?
    {
        return Ok(None);
    }
    client
        .load_cache(path)
        .map(Some)
        .context("Could not import Antigravity cache; use --login for a fresh sign-in")
}
