//! Parse SPIRE server JWT trust bundles and verify SVID signing-key alignment.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Deserialize)]
struct Jwks {
    #[serde(default)]
    keys: Vec<JwkKey>,
}
#[derive(Deserialize)]
struct JwkKey {
    kid: Option<String>,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct BundleSet {
    pub key_ids: BTreeMap<String, Vec<String>>,
}

impl BundleSet {
    pub(crate) fn from_wire(raw: HashMap<String, Vec<u8>>) -> Result<Self> {
        let mut key_ids = BTreeMap::new();
        for (domain, payload) in raw {
            let domain = super::validate_trust_domain(&domain)?;
            let jwks: Jwks = serde_json::from_slice(&payload)
                .with_context(|| format!("Invalid JWKS bundle for trust domain {domain}"))?;
            let mut kids: Vec<String> = jwks
                .keys
                .into_iter()
                .filter_map(|k| k.kid.filter(|id| !id.trim().is_empty()))
                .collect();
            kids.sort();
            kids.dedup();
            key_ids.insert(domain, kids);
        }
        Ok(Self { key_ids })
    }

    pub(crate) fn verify_svid(&self, domain: &str, kid: Option<&str>) -> Result<Vec<String>> {
        let kids = self
            .key_ids
            .get(domain)
            .with_context(|| format!("SPIRE bundle set is missing trust domain {domain}"))?;
        if let Some(kid) = kid
            && !kids.is_empty()
        {
            ensure!(
                kids.iter().any(|candidate| candidate == kid),
                "SPIRE SVID key ID is not in the active SPIRE server bundle for {domain}"
            );
        }
        Ok(kids.clone())
    }

    pub(crate) fn trust_domains(&self) -> Vec<String> {
        self.key_ids.keys().cloned().collect()
    }
}
