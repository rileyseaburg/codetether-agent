//! Bounded reads from pinned regular-file handles and create-only copies.
use super::{descriptor::Entry, filesystem, modes};
use crate::{Digest, Error, Result};
use cap_std::fs::{Dir, OpenOptions};
use std::{
    io::{Read, Write},
    path::Path,
};
pub(super) const MAX_FILE: u64 = 16 * 1024 * 1024;
pub(super) const MAX_TOTAL: usize = 64 * 1024 * 1024;

pub(super) fn read(dir: &Dir, path: &Path) -> Result<(Entry, Vec<u8>)> {
    let parent = filesystem::parent(dir, path, false)?;
    let name = path.file_name().ok_or(Error::InvalidInput)?;
    let mut file = filesystem::open(&parent, Path::new(name), false)?;
    let before = file.metadata()?;
    if before.len() > MAX_FILE {
        return Err(Error::InvalidInput);
    }
    let mode = modes::get(&before)?;
    let mut bytes = Vec::new();
    std::io::Read::by_ref(&mut file)
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    if bytes.len() as u64 > MAX_FILE
        || before.len() != bytes.len() as u64
        || after.len() != before.len()
        || before.modified()? != after.modified()?
        || modes::get(&after)? != mode
    {
        return Err(Error::Integrity);
    }
    Ok((
        Entry {
            content: Digest::of(&bytes),
            mode,
        },
        bytes,
    ))
}

pub(super) fn write(dir: &Dir, path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let parent = filesystem::parent(dir, path, true)?;
    let name = path.file_name().ok_or(Error::InvalidInput)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = parent.open_with(name, &options)?;
    file.write_all(bytes)?;
    modes::file(&file, mode)?;
    filesystem::sync(&parent)
}
