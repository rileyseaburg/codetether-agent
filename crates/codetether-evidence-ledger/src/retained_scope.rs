//! Preserve previously recorded scope when only a working tail is available.
use crate::{ledger::ScopeLedger, scope_item::ScopeItem};
/// Restore same-session scope hints without inheriting legacy proof claims.
/// # Errors
/// Returns read/decoding errors rather than replacing damaged retained scope.
/// # Arguments
/// `ledger` contains the current working-window observations.
/// # Returns
/// Merges older deliverables as pending; never imports another session's scope.
/// # Examples
/// ```no_run
/// let mut ledger = codetether_evidence_ledger::ledger::build("s", &[]);
/// codetether_evidence_ledger::retained_scope::restore(&mut ledger).unwrap();
/// ```
pub fn restore(ledger: &mut ScopeLedger) -> std::io::Result<()> {
    let path = crate::ledger_path::for_session(&ledger.session_id);
    match std::fs::read(path) {
        Ok(body) => {
            let old: ScopeLedger = serde_json::from_slice(&body)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
            if old.session_id != ledger.session_id {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "scope session mismatch",
                ));
            }
            merge(ledger, old);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
/// Merge retained hints; these are not the authoritative task-completion log.
/// # Arguments
/// `ledger` is the destination; `old` supplies earlier scope hints.
/// # Returns
/// Adds missing same-session deliverables as unverified pending work.
/// # Examples
/// ```
/// let mut ledger = codetether_evidence_ledger::ledger::build("s", &[]);
/// codetether_evidence_ledger::retained_scope::merge(&mut ledger, codetether_evidence_ledger::ledger::build("s", &[]));
/// assert!(ledger.items.is_empty());
/// ```
pub fn merge(ledger: &mut ScopeLedger, old: ScopeLedger) {
    if old.session_id != ledger.session_id {
        return;
    }
    for item in old.items {
        if !ledger
            .items
            .iter()
            .any(|current| current.deliverable == item.deliverable)
        {
            ledger
                .items
                .push(ScopeItem::new(item.deliverable, "pending".into(), &[]));
        }
    }
}
