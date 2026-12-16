//! Interpret package metadata without reading the instruction body.
use crate::{files, frontmatter};
use std::{fs::File, path::PathBuf};

pub(crate) struct Skill {
    pub name: String,
    pub path: PathBuf,
    pub description: String,
    pub manual: bool,
    pub offset: u64,
}

pub(super) fn inspect(path: PathBuf) -> Option<(Skill, File)> {
    let file = File::open(&path).ok()?;
    let size = file.metadata().ok()?.len();
    if size == 0 || size > files::MAX_BYTES {
        return None;
    }
    let (header, offset) = frontmatter::read(&file)?;
    let fallback = files::fallback(&path)?;
    let name = header.name.as_deref().unwrap_or(fallback).trim();
    if offset >= size || !valid(name) {
        return None;
    }
    let skill = Skill {
        name: name.into(),
        path,
        description: summary(header.description.as_deref().unwrap_or_default()),
        manual: header.disable_model_invocation,
        offset,
    };
    Some((skill, file))
}

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !matches!(name, "." | "..")
        && !name.contains(['/', '\\', '<', '>'])
        && !name.contains(char::is_control)
}

fn summary(description: &str) -> String {
    let line = description.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>'))
        .take(256)
        .collect()
}
