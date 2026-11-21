//! Validate SPIFFE JWT-SVID claims (`sub`, `aud`, `exp`, trust domain) in memory.

use super::{SpiffeIdentity, claims_decode::decode_jws, parse_spiffe_id};
use anyhow::{Result, ensure};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct ParsedSvid {
    pub identity: SpiffeIdentity,
    pub expires_at: Option<u64>,
}

pub(crate) fn validate_jwt_svid(
    token: &str,
    expected_audience: &str,
    expected_trust_domain: Option<&str>,
    expected_spiffe_id: Option<&str>,
) -> Result<ParsedSvid> {
    let claims = decode_jws(token)?;
    let identity = parse_spiffe_id(&claims.sub)?;
    let audiences = claims.aud.map(|aud| aud.into_vec()).unwrap_or_default();
    ensure!(
        audiences.iter().any(|aud| aud == expected_audience),
        "SPIFFE SVID audience does not include '{expected_audience}'"
    );
    if let Some(exp) = claims.exp {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        ensure!(exp > now, "SPIFFE JWT-SVID has expired");
    }
    if let Some(domain) = expected_trust_domain {
        ensure!(
            identity.trust_domain == domain,
            "SPIFFE SVID trust domain '{}' does not match expected '{domain}'",
            identity.trust_domain
        );
    }
    if let Some(expected_id) = expected_spiffe_id {
        ensure!(
            identity.spiffe_id == expected_id,
            "SPIFFE SVID subject '{}' does not match expected '{expected_id}'",
            identity.spiffe_id
        );
    }
    Ok(ParsedSvid {
        identity,
        expires_at: claims.exp,
    })
}
