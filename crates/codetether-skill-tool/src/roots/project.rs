//! Nearest project wins. Never inherit skills above the enclosing Git checkout.
use super::providers;
use std::path::{Path, PathBuf};

pub(super) fn paths(cwd: &Path) -> Vec<PathBuf> {
    let Ok(cwd) = cwd.canonicalize() else {
        return Vec::new();
    };
    let root = cwd
        .ancestors()
        .find(|p| p.join(".git").exists())
        .unwrap_or(&cwd);
    let mut paths = Vec::new();
    for dir in cwd.ancestors() {
        for provider in providers::project() {
            let path = dir.join(provider).join("skills");
            // Reject repository redirects, including symlinked provider directories.
            if path.is_dir() && path.canonicalize().is_ok_and(|p| p == path) {
                paths.push(path);
            }
        }
        if dir == root {
            break;
        }
    }
    paths
}
