//! Cached SearXNG URL resolution: explicit env -> Vault -> LAN auto-detection.
use super::config::{
    SEARXNG_VAULT_SECRET_PATH, autodetect_enabled, configured, push_unique, static_candidates,
};
use super::{mdns, probe};
use std::{
    sync::LazyLock,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

const HIT_TTL: Duration = Duration::from_secs(300);
const MISS_TTL: Duration = Duration::from_secs(60);

struct Cached {
    url: Option<String>,
    expires_at: Instant,
}

static CACHE: LazyLock<RwLock<Option<Cached>>> = LazyLock::new(|| RwLock::new(None));

/// Resolve a reachable SearXNG base URL via env, Vault, or LAN auto-detection.
pub(crate) async fn resolve(client: &reqwest::Client) -> Option<String> {
    if let Some(explicit) = configured() {
        return Some(explicit);
    }
    if let Some(vault_url) = load_from_vault().await {
        return Some(vault_url);
    }
    if !autodetect_enabled() {
        return None;
    }
    if let Some(cached) = read_cache().await {
        return cached;
    }
    let mut candidates = mdns::discover().await;
    for candidate in static_candidates() {
        push_unique(&mut candidates, &candidate);
    }
    let found = probe::probe_first(client, candidates).await;
    if let Some(ref url) = found {
        tracing::info!(url = %url, "Auto-detected SearXNG on local network");
    }
    write_cache(found.clone()).await;
    found
}

async fn read_cache() -> Option<Option<String>> {
    let guard = CACHE.read().await;
    let entry = guard.as_ref()?;
    (Instant::now() < entry.expires_at).then(|| entry.url.clone())
}

async fn write_cache(url: Option<String>) {
    let ttl = if url.is_some() { HIT_TTL } else { MISS_TTL };
    let mut guard = CACHE.write().await;
    *guard = Some(Cached {
        url,
        expires_at: Instant::now() + ttl,
    });
}

async fn load_from_vault() -> Option<String> {
    let manager = codetether_secrets::ensure_secrets_manager()
        .await
        .ok()
        .flatten()?;
    let secrets = match manager.get_secret_at_path(SEARXNG_VAULT_SECRET_PATH).await {
        Ok(Some(s)) => s,
        _ => manager
            .get_provider_secrets("searxng")
            .await
            .ok()
            .flatten()?,
    };
    secrets
        .base_url
        .or_else(|| {
            secrets
                .extra
                .get("url")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
