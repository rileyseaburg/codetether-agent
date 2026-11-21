//! Process-wide SPIRE-attested SPIFFE ID synchronized at runtime.

use std::sync::RwLock;

static SYNCED_SPIFFE_ID: RwLock<Option<String>> = RwLock::new(None);

/// Record or clear the SPIRE-attested SPIFFE ID for this process.
///
/// Environment overrides (`CODETETHER_SPIFFE_ID`, `SPIFFE_ID`) still take
/// precedence when explicitly set; otherwise [`super::runtime_spiffe_id`]
/// returns this synchronized workload identity.
///
/// # Arguments
///
/// * `spiffe_id` — Verified `spiffe://` URI from SPIRE, or `None` to clear.
///
/// # Examples
///
/// ```
/// use codetether_provenance::{bind_runtime_spiffe_id, runtime_spiffe_id};
///
/// bind_runtime_spiffe_id(Some("spiffe://codetether.io/ns/a2a-system/sa/worker"));
/// assert!(runtime_spiffe_id().is_some());
/// bind_runtime_spiffe_id(None);
/// ```
pub fn bind_runtime_spiffe_id(spiffe_id: Option<&str>) {
    let normalized = spiffe_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Ok(mut slot) = SYNCED_SPIFFE_ID.write() {
        *slot = normalized;
    }
}

pub(super) fn synced_spiffe_id() -> Option<String> {
    SYNCED_SPIFFE_ID.read().ok().and_then(|slot| slot.clone())
}
