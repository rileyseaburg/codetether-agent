//! Collect skill entry points in stable order without following nested links.
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub(crate) const MAX_BYTES: u64 = 256 * 1024;

pub(crate) fn candidates(root: &Path) -> Vec<PathBuf> {
    let mut packages = Vec::new();
    let mut flat = Vec::new();
    let entries = WalkDir::new(root)
        .max_depth(8)
        .follow_root_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| !matches!(e.file_name().to_str(), Some(".git" | "node_modules")));
    for entry in entries.take(4096).flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.file_name() == "SKILL.md" {
            packages.push(entry.into_path());
        } else if entry.depth() == 1 && entry.path().extension().is_some_and(|s| s == "md") {
            flat.push(entry.into_path());
        }
    }
    packages.extend(flat);
    packages
}

pub(crate) fn fallback(path: &Path) -> Option<&str> {
    if path.file_name()? == "SKILL.md" {
        path.parent()?.file_name()?.to_str()
    } else {
        path.file_stem()?.to_str()
    }
}
