//! Cryptographically verify SPIFFE JWT-SVIDs against the live SPIRE server JWK Set.

use super::bundle_set::BundleSet;
use anyhow::{Context, Result, anyhow, bail};
use jsonwebtoken::{DecodingKey, Validation, decode, decode_header};
use serde_json::Value;

impl BundleSet {
    pub(crate) fn verify_svid(
        &self,
        domain: &str,
        token: &str,
        audience: &str,
    ) -> Result<Vec<String>> {
        let _ = jsonwebtoken::crypto::aws_lc::DEFAULT_PROVIDER.install_default();
        let set = self
            .jwks
            .get(domain)
            .with_context(|| format!("SPIRE bundle set is missing trust domain {domain}"))?;
        let header = decode_header(token).map_err(|_| anyhow!("Invalid SPIFFE SVID JWS header"))?;
        let candidates: Vec<_> = match header.kid.as_deref() {
            Some(kid) => set
                .keys
                .iter()
                .filter(|k| k.common.key_id.as_deref() == Some(kid))
                .collect(),
            None => set.keys.iter().collect(),
        };
        if candidates.is_empty() {
            bail!("SPIRE SVID key ID is not in the active SPIRE server bundle for {domain}");
        }
        let mut validation = Validation::new(header.alg);
        validation.set_audience(&[audience]);
        let verified = candidates.iter().any(|jwk| {
            DecodingKey::from_jwk(jwk)
                .ok()
                .and_then(|key| decode::<Value>(token, &key, &validation).ok())
                .is_some()
        });
        if !verified {
            bail!("SPIRE SVID cryptographic signature failed verification against {domain} bundle");
        }
        let mut kids: Vec<String> = set
            .keys
            .iter()
            .filter_map(|k| k.common.key_id.clone().filter(|id| !id.trim().is_empty()))
            .collect();
        kids.sort();
        kids.dedup();
        Ok(kids)
    }
}
