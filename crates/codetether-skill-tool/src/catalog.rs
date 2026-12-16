//! Resolve identical names in search order for listing, advertising and loading.
use crate::{files, roots::Scope};
use std::{collections::HashSet, fs::File};

mod entry;
pub(crate) use entry::Skill;

// Keep the inspected handle for load so replacing a file cannot redirect
// the body read. Listing drops each handle before inspecting the next entry.
pub(crate) fn entries(scope: &Scope) -> impl Iterator<Item = (Skill, File)> {
    let mut seen = HashSet::new();
    let mut names = HashSet::new();
    scope
        .paths()
        .into_iter()
        .filter_map(|path| path.canonicalize().ok())
        .filter(move |root| root.is_dir() && seen.insert(root.clone()))
        .flat_map(|root| files::candidates(&root))
        .filter_map(entry::inspect)
        .filter(move |(skill, _)| names.insert(skill.name.clone()))
}
