//! Reads recent evidence writeback files and summarises them for prompt
//! injection, closing the loop between `writeback_persist` and future turns.
//!
//! Reads the most recent N writeback JSON files from
//! `.codetether/memory-writeback/` and renders a compact digest so the model
//! sees what was proven in prior sessions without relying on full recall.

use std::path::Path;

/// Maximum writeback files to scan per prompt build.
const MAX_RECENT: usize = 5;

/// Maximum evidence items to surface per file.
pub(super) const MAX_ITEMS_PER_FILE: usize = 3;

/// Render a digest of recent evidence writebacks for `cwd`.
/// Render recent writeback evidence as a bounded prompt digest.
/// # Arguments
/// `cwd` selects the workspace containing the writeback directory.
/// # Returns
/// A formatted digest, or an empty string if no usable entries exist.
/// # Examples
/// ```no_run
/// let _digest = codetether_evidence_ledger::writeback_read::render(std::path::Path::new("."));
/// ```
pub fn render(cwd: &Path) -> String {
    let dir = cwd.join(".codetether").join("memory-writeback");
    if !dir.exists() {
        return String::new();
    }
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |x| x == "json"))
        .collect();
    entries.sort_by_key(|e| {
        std::cmp::Reverse((e.metadata().and_then(|m| m.modified()).ok(), e.file_name()))
    });
    let items: Vec<String> = entries
        .iter()
        .take(MAX_RECENT)
        .flat_map(|e| super::writeback_items::read_items(&e.path()))
        .take(MAX_ITEMS_PER_FILE * MAX_RECENT)
        .collect();
    if items.is_empty() {
        return String::new();
    }
    format!(
        "Recent unverified observations (legacy labels are not proof):\n{}",
        items.join("\n")
    )
}
