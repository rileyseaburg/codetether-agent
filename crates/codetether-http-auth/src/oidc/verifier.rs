//! Keycloak OIDC JWT + RFC 9449 DPoP verification.

use super::config::OidcDpopConfig;
use super::dpop::verify_dpop_proof;
use super::jwks::JwksCache;
use super::replay::ReplayCache;
use crate::JwtClaims;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::time::Duration;

const ALLOWED_TOKEN_ALGS: &[Algorithm] = &[
    Algorithm::RS256,
    Algorithm::RS384,
    Algorithm::RS512,
    Algorithm::ES256,
    Algorithm::ES384,
    Algorithm::PS256,
];

#[derive(Debug, Deserialize)]
struct CnfClaim {
    jkt: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RealmAccessClaim {
    #[serde(default)]
    roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct OidcAccessClaims {
    sub: String,
    #[serde(default)]
    azp: Option<String>,
    #[serde(default)]
    cnf: Option<CnfClaim>,
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    realm_access: Option<RealmAccessClaim>,
    #[serde(default)]
    groups: Vec<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    tenant_id: Option<String>,
}

/// Verifier for Keycloak-issued DPoP-bound JWT access tokens.
#[derive(Debug, Clone)]
pub struct OidcDpopVerifier {
    config: OidcDpopConfig,
    jwks: JwksCache,
    replay: ReplayCache,
}

impl OidcDpopVerifier {
    /// Build a live verifier backed by the configured JWKS endpoint.
    pub fn new(config: OidcDpopConfig) -> Self {
        let jwks = JwksCache::new(
            config.jwks_uri.clone(),
            Duration::from_secs(config.jwks_cache_ttl_secs),
        );
        let replay = ReplayCache::new(Duration::from_secs(
            config.proof_max_age_secs + config.clock_skew_secs,
        ));
        Self {
            config,
            jwks,
            replay,
        }
    }

    /// Build a verifier with a static JWKS for deterministic tests.
    pub fn with_static_jwks(config: OidcDpopConfig, jwks: JwksCache) -> Self {
        let replay = ReplayCache::new(Duration::from_secs(
            config.proof_max_age_secs + config.clock_skew_secs,
        ));
        Self {
            config,
            jwks,
            replay,
        }
    }

    /// Verify a `DPoP` access token and its accompanying `DPoP` proof JWT.
    ///
    /// Returns verified [`JwtClaims`] on success or a bounded reason code on failure.
    pub async fn verify(
        &self,
        access_token: &str,
        dpop_proof: &str,
        method: &str,
        request_path: &str,
    ) -> Result<JwtClaims, &'static str> {
        let header = decode_header(access_token).map_err(|_| "token_invalid_header")?;
        if !ALLOWED_TOKEN_ALGS.contains(&header.alg) {
            return Err("token_disallowed_alg");
        }
        let kid = header.kid.as_deref().ok_or("token_missing_kid")?;

        // Build canonical external HTU from trusted server origin (never Host/X-Forwarded headers).
        let canonical_htu = format!("{}{}", self.config.external_origin, request_path);

        // Verify the DPoP proof cryptographically before or alongside JWT verification.
        let proof = verify_dpop_proof(
            dpop_proof,
            method,
            &canonical_htu,
            access_token,
            self.config.proof_max_age_secs,
            &self.replay,
        )?;

        let jwk = self.jwks.find_key(kid).await?;
        let decoding_key = DecodingKey::from_jwk(&jwk).map_err(|_| "jwks_invalid_key")?;

        let mut validation = Validation::new(header.alg);
        validation.set_issuer(&[&self.config.issuer]);
        validation.set_audience(&[&self.config.audience]);
        validation.leeway = self.config.clock_skew_secs;
        validation.validate_exp = true;

        let token_data = decode::<OidcAccessClaims>(access_token, &decoding_key, &validation)
            .map_err(|_| "token_verification_failed")?;
        let claims = token_data.claims;

        if claims.sub.trim().is_empty() {
            return Err("token_missing_sub");
        }

        let azp = claims.azp.as_deref().ok_or("token_missing_azp")?;
        if !self
            .config
            .allowed_client_ids
            .iter()
            .any(|allowed| allowed == azp)
        {
            return Err("token_disallowed_azp");
        }

        let bound_jkt = claims
            .cnf
            .as_ref()
            .and_then(|c| c.jkt.as_deref())
            .ok_or("token_missing_cnf_jkt")?;
        if bound_jkt != proof.jkt {
            return Err("token_jkt_mismatch");
        }

        let mut roles = BTreeSet::new();
        for role in claims.roles {
            roles.insert(role);
        }
        if let Some(realm_access) = claims.realm_access {
            for role in realm_access.roles {
                roles.insert(role);
            }
        }
        // Map recognized policy roles from groups only if explicitly named (never auto-admin).
        for group in &claims.groups {
            let clean = group.trim_start_matches('/');
            if matches!(clean, "admin" | "a2a-admin" | "operator" | "editor" | "viewer") {
                roles.insert(clean.to_string());
            }
        }

        let scopes = claims
            .scope
            .unwrap_or_default()
            .split_whitespace()
            .map(ToString::to_string)
            .collect();

        Ok(JwtClaims {
            topics: Vec::new(),
            subject: Some(claims.sub),
            scopes,
            roles: roles.into_iter().collect(),
            tenant_id: claims.tenant_id,
            auth_source: Some("keycloak_dpop".to_string()),
        })
    }
}
