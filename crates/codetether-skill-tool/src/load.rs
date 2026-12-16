//! Resolve by catalog key only. Caller input is never joined onto a path.
use super::{
    catalog::{self, Skill},
    files,
    roots::Scope,
};
use anyhow::{Context, Result, ensure};
use std::io::{Read, Seek, SeekFrom};

pub(super) fn load(scope: &Scope, name: &str) -> Result<(Skill, String)> {
    let (skill, mut file) = catalog::entries(scope)
        .find(|(skill, _)| skill.name == name)
        .context("Unknown skill. Use action=list to see available names.")?;
    file.seek(SeekFrom::Start(skill.offset))?;
    let mut body = String::new();
    file.take(files::MAX_BYTES + 1).read_to_string(&mut body)?;
    ensure!(body.len() as u64 <= files::MAX_BYTES, "Skill too large");
    ensure!(!body.trim().is_empty(), "Empty skill");
    Ok((skill, body))
}
