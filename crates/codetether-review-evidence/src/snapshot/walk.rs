//! Seal newly created directory trees with bounded, no-follow traversal.
use super::{filesystem, modes};
use crate::{Error, Result};
use cap_std::fs::Dir;
use std::path::Path;

pub(super) fn seal(dir: &Dir, depth: usize, remaining: &mut usize) -> Result<()> {
    if depth > 64 {
        return Err(Error::InvalidInput);
    }
    for entry in dir.entries()? {
        *remaining = remaining.checked_sub(1).ok_or(Error::InvalidInput)?;
        let entry = entry?;
        let kind = entry.file_type()?;
        let name = entry.file_name();
        if kind.is_dir() {
            seal(
                &filesystem::child(dir, Path::new(&name), false)?,
                depth + 1,
                remaining,
            )?;
        } else if kind.is_file() {
            let file = filesystem::open(dir, Path::new(&name), false)?;
            if modes::get(&file.metadata()?)? & 0o222 != 0 {
                return Err(Error::Integrity);
            }
        } else {
            return Err(Error::InvalidInput);
        }
    }
    modes::directory(dir)
}
