//! Parse SPIRE server JWT trust bundles (`spiffe://<trust-domain>` -> JWK Set).

use anyhow::{Context, Result};
use jsonwebtoken::jwk::JwkSet;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Default)]
pub(crate) struct BundleSet {
    pub jwks: BTreeMap<String, JwkSet>,
}

impl BundleSet {
    pub(crate) fn from_wire(raw: HashMap<String, Vec<u8>>) -> Result<Self> {
        let mut jwks = BTreeMap::new();
        for (key, payload) in raw {
            let trimmed = key.trim();
            let stripped = trimmed
                .strip_prefix("spiffe://")
                .unwrap_or(trimmed)
                .trim_end_matches('/');
            let domain = super::validate_trust_domain(stripped)?;
            let set: JwkSet = serde_json::from_slice(&payload)
                .with_context(|| format!("Invalid JWKS bundle for trust domain {domain}"))?;
            jwks.insert(domain, set);
        }
        Ok(Self { jwks })
    }

    pub(crate) fn trust_domains(&self) -> Vec<String> {
        self.jwks.keys().cloned().collect()
    }
}
