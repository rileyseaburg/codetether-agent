//! Select an unambiguous `JwtSvidEntry` from a SPIRE `FetchJWTSVID` response.

use super::proto::JwtSvidEntry;
use anyhow::{Result, bail, ensure};

pub(super) fn select_entry(
    mut svids: Vec<JwtSvidEntry>,
    requested_spiffe_id: Option<&str>,
) -> Result<JwtSvidEntry> {
    if svids.is_empty() {
        bail!("SPIRE agent returned no JWT-SVID for this workload");
    }
    let chosen = if let Some(expected) = requested_spiffe_id {
        svids
            .into_iter()
            .find(|item| item.spiffe_id == expected)
            .ok_or_else(|| {
                anyhow::anyhow!("SPIRE agent returned no JWT-SVID matching '{expected}'")
            })?
    } else if svids.len() == 1 {
        svids.remove(0)
    } else {
        let mut defaults: Vec<_> = svids.into_iter().filter(|i| i.hint == "default").collect();
        if defaults.len() == 1 {
            defaults.remove(0)
        } else {
            bail!(
                "Multiple SPIFFE identities are registered for this caller; set VAULT_SPIFFE_ID or --spiffe-id"
            );
        }
    };
    ensure!(!chosen.svid.trim().is_empty(), "SPIRE returned empty SVID");
    Ok(chosen)
}
