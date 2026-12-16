//! Bounded JWKS cache with rate-limited refresh on unknown key IDs.

use jsonwebtoken::jwk::{Jwk, JwkSet};
use reqwest::redirect::Policy;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug)]
struct CachedJwks {
    set: JwkSet,
    fetched_at: Instant,
    static_only: bool,
}

/// Thread-safe JWKS cache for verifying OIDC access token signatures.
#[derive(Debug, Clone)]
pub struct JwksCache {
    jwks_uri: String,
    ttl: Duration,
    client: reqwest::Client,
    inner: Arc<RwLock<Option<CachedJwks>>>,
}

impl JwksCache {
    /// Create a live JWKS cache backed by `jwks_uri`.
    pub fn new(jwks_uri: String, ttl: Duration) -> Self {
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            jwks_uri,
            ttl,
            client,
            inner: Arc::new(RwLock::new(None)),
        }
    }

    /// Create a static JWKS cache for deterministic tests.
    pub fn with_static_jwk_set(set: JwkSet) -> Self {
        Self {
            jwks_uri: String::new(),
            ttl: Duration::from_secs(3600),
            client: reqwest::Client::new(),
            inner: Arc::new(RwLock::new(Some(CachedJwks {
                set,
                fetched_at: Instant::now(),
                static_only: true,
            }))),
        }
    }

    /// Look up a JWK by `kid`, performing at most one bounded refresh on miss
    /// or cache expiry.
    pub async fn find_key(&self, kid: &str) -> Result<Jwk, &'static str> {
        {
            let guard = self.inner.read().await;
            if let Some(cached) = guard.as_ref() {
                let fresh = cached.static_only || cached.fetched_at.elapsed() < self.ttl;
                if fresh && let Some(jwk) = cached.set.find(kid) {
                    return Ok(jwk.clone());
                }
                if cached.static_only {
                    return Err("unknown_kid");
                }
            }
        }

        self.refresh_if_allowed().await?;

        let guard = self.inner.read().await;
        guard
            .as_ref()
            .and_then(|cached| cached.set.find(kid))
            .cloned()
            .ok_or("unknown_kid")
    }

    async fn refresh_if_allowed(&self) -> Result<(), &'static str> {
        let mut guard = self.inner.write().await;
        if let Some(cached) = guard.as_ref() {
            if cached.static_only {
                return Ok(());
            }
            // Rate-limit refresh attempts to at most once every 10 seconds.
            if cached.fetched_at.elapsed() < Duration::from_secs(10) {
                return Ok(());
            }
        }

        let response = self
            .client
            .get(&self.jwks_uri)
            .send()
            .await
            .map_err(|_| "jwks_fetch_failed")?;
        if !response.status().is_success() {
            return Err("jwks_http_error");
        }
        let set: JwkSet = response.json().await.map_err(|_| "jwks_decode_failed")?;
        *guard = Some(CachedJwks {
            set,
            fetched_at: Instant::now(),
            static_only: false,
        });
        Ok(())
    }
}
