//! Reconcile only paths tracked by the tool runtime, never arbitrary external paths.
use std::{
    collections::{BTreeMap, HashSet},
    path::{Component, Path, PathBuf},
};
type Stamp = Option<(u64, u128)>;

mod stamp;
use stamp::stamp;

pub(super) fn capture(cwd: &Path, touched: &HashSet<PathBuf>) -> BTreeMap<String, Stamp> {
    let root = cwd.canonicalize().unwrap_or_else(|_| cwd.to_owned());
    let mut files: Vec<_> = touched.iter().collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let relative = path.strip_prefix(cwd).unwrap_or(path);
            if !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            {
                return None;
            }
            Some((relative.to_str()?.to_owned(), stamp(&root, relative)))
        })
        .take(64)
        .collect()
}

pub(super) fn changed(cwd: &Path, files: &BTreeMap<String, Stamp>) -> Vec<String> {
    let root = cwd.canonicalize().unwrap_or_else(|_| cwd.to_owned());
    files
        .iter()
        .filter(|(name, saved)| saved.is_none() || stamp(&root, Path::new(name)) != **saved)
        .take(12)
        .map(|(name, _)| name.chars().take(160).collect())
        .collect()
}

#[cfg(test)]
mod tests;
