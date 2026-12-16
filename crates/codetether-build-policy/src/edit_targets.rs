//! Distinguish explicit workspace edits from investigative build requests.
use codetether_context_policy::transcript::latest_user_text;
use codetether_provider_core::Message;
use std::path::{Path, PathBuf};

/// Identify named files for which the user explicitly requested a change.
/// # Arguments
/// * `messages` — Current conversation.
/// * `cwd` — Workspace in which to resolve file names.
/// # Returns
/// Up to 16 candidate paths. Investigation and read-only requests return none.
/// # Examples
/// ```
/// assert!(codetether_build_policy::edit_targets(&[], std::path::Path::new(".")).is_empty());
/// ```
pub fn edit_targets(messages: &[Message], cwd: &Path) -> Vec<PathBuf> {
    let text = latest_user_text(messages).unwrap_or_default();
    let request = super::request_scope::explicit(&text);
    let lower = request.trim().to_ascii_lowercase();
    let exclusions = [
        "do not ",
        "don't ",
        "read-only",
        "read only",
        "no changes",
        "without changing",
        "without editing",
        "dry run",
        "only explain",
    ];
    if exclusions.iter().any(|phrase| lower.contains(phrase)) {
        return vec![];
    }
    let mut action = lower.strip_prefix("in build mode, ").unwrap_or(&lower);
    for prefix in ["can you ", "could you ", "would you ", "please "] {
        action = action.strip_prefix(prefix).unwrap_or(action).trim_start();
    }
    let verb = action.split_whitespace().next().unwrap_or_default();
    let changes = [
        "replace",
        "patch",
        "edit",
        "update",
        "change",
        "fix",
        "implement",
        "refactor",
        "remove",
        "rename",
        "delete",
        "modify",
    ];
    let create = ["create", "write", "add"].contains(&verb);
    if !create && !changes.contains(&verb) && !action.starts_with("make a concrete change ") {
        return vec![];
    }
    super::paths::candidates(request, cwd, 16, create)
        .into_iter()
        .map(|path| cwd.join(path))
        .collect()
}
