//! Configuration for Keycloak OIDC + RFC 9449 DPoP verification.

use std::env;

/// Configuration for verifying Keycloak-issued DPoP-bound JWT access tokens.
#[derive(Debug, Clone)]
pub struct OidcDpopConfig {
    /// Expected exact `iss` claim (e.g. `https://auth.quantum-forge.io/realms/quantum-forge`).
    pub issuer: String,
    /// Trusted JWKS URL for fetching issuer public keys.
    pub jwks_uri: String,
    /// Required `aud` claim (e.g. `codetether-api`).
    pub audience: String,
    /// Allowed `azp` client IDs (e.g. `["codetether-ios"]`).
    pub allowed_client_ids: Vec<String>,
    /// Canonical external HTTPS origin used to compute expected DPoP `htu`
    /// without trusting client-controlled `Host` or `X-Forwarded-*` headers.
    pub external_origin: String,
    /// Allowed clock skew in seconds for `exp`/`nbf` validation.
    pub clock_skew_secs: u64,
    /// Maximum DPoP proof age (`iat` window) in seconds.
    pub proof_max_age_secs: u64,
    /// JWKS cache TTL in seconds.
    pub jwks_cache_ttl_secs: u64,
}

impl OidcDpopConfig {
    /// Load OIDC/DPoP configuration from environment variables.
    ///
    /// Returns `None` when `CODETETHER_OIDC_ISSUER` is unset or empty.
    pub fn from_env() -> Option<Self> {
        let issuer = env::var("CODETETHER_OIDC_ISSUER")
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty())?;

        let jwks_uri = env::var("CODETETHER_OIDC_JWKS_URI")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| format!("{issuer}/protocol/openid-connect/certs"));

        let audience = env::var("CODETETHER_OIDC_AUDIENCE")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "codetether-api".to_string());

        let allowed_client_ids = env::var("CODETETHER_OIDC_CLIENT_IDS")
            .ok()
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| vec!["codetether-ios".to_string()]);

        let external_origin = env::var("CODETETHER_PUBLIC_ORIGIN")
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "https://server.codetether.run".to_string());

        Some(Self {
            issuer,
            jwks_uri,
            audience,
            allowed_client_ids,
            external_origin,
            clock_skew_secs: 60,
            proof_max_age_secs: 120,
            jwks_cache_ttl_secs: 300,
        })
    }
}
