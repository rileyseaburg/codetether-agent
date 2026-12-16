//! Metadata comparisons stay within the selected workspace.
use super::{Component, Path, Stamp};
use std::time::UNIX_EPOCH;
pub(super) fn stamp(root: &Path, relative: &Path) -> Stamp {
    if !relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return None;
    }
    let path = root.join(relative).canonicalize().ok()?;
    if !path.starts_with(root) {
        return None;
    }
    let meta = path.metadata().ok()?;
    Some((
        meta.len(),
        meta.modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos(),
    ))
}
