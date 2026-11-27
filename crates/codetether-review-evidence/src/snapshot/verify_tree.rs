//! Exact file and directory matching; unknown entries fail before traversal.
use super::{descriptor::Entry, files, filesystem, modes};
use crate::{Error, Result};
use cap_std::fs::Dir;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

pub(super) fn verify(dir: &Dir, expected: &BTreeMap<PathBuf, Entry>) -> Result<()> {
    let mut files = expected.clone();
    let mut dirs = BTreeSet::new();
    for file in files.keys() {
        for parent in file
            .ancestors()
            .skip(1)
            .filter(|p| !p.as_os_str().is_empty())
        {
            dirs.insert(parent.to_path_buf());
        }
    }
    descend(dir, Path::new(""), &mut files, &mut dirs, &mut 0)?;
    if !files.is_empty() || !dirs.is_empty() {
        return Err(Error::Integrity);
    }
    Ok(())
}

fn descend(
    dir: &Dir,
    base: &Path,
    expected: &mut BTreeMap<PathBuf, Entry>,
    directories: &mut BTreeSet<PathBuf>,
    total: &mut usize,
) -> Result<()> {
    modes::readonly(dir)?;
    for entry in dir.entries()? {
        let entry = entry?;
        let name = entry.file_name();
        let path = base.join(&name);
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if !directories.remove(&path) {
                return Err(Error::Integrity);
            }
            let child = filesystem::child(dir, Path::new(&name), false)?;
            descend(&child, &path, expected, directories, total)?;
        } else if kind.is_file() {
            let wanted = expected.remove(&path).ok_or(Error::Integrity)?;
            let (actual, bytes) = files::read(dir, Path::new(&name))?;
            *total = total.checked_add(bytes.len()).ok_or(Error::InvalidInput)?;
            if actual.content != wanted.content
                || actual.mode != (wanted.mode & 0o555)
                || *total > files::MAX_TOTAL
            {
                return Err(Error::Integrity);
            }
        } else {
            return Err(Error::Integrity);
        }
    }
    Ok(())
}
