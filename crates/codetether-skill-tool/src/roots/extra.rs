//! Resolve extra skill directories relative to the assigned workspace.
use std::{
    env,
    path::{Path, PathBuf},
};

pub(super) fn paths(cwd: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(paths) = env::var_os("CODETETHER_SKILLS_DIRS") {
        roots.extend(
            env::split_paths(&paths)
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| cwd.join(p)),
        );
    }
    if let Ok(paths) = env::var("COPILOT_SKILLS_DIRS") {
        roots.extend(
            paths
                .split(',')
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| cwd.join(p)),
        );
    }
    roots
}
