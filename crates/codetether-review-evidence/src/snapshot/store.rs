//! Append-only publication reservations prevent silent repair of partial copies.
use super::{files, filesystem, modes};
use crate::{Error, Result};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

pub(super) fn open(root: &Path, create: bool) -> Result<Dir> {
    let dir = Dir::open_ambient_dir(root, ambient_authority())?;
    let managed = filesystem::child(&dir, Path::new(".codetether-worktrees"), create)?;
    let store = filesystem::child(&managed, Path::new("review-snapshots"), create)?;
    if create {
        filesystem::sync(&dir)?;
        filesystem::sync(&managed)?;
    }
    Ok(store)
}
pub(super) fn path(root: &Path, id: &str) -> PathBuf {
    root.join(".codetether-worktrees/review-snapshots")
        .join(id)
        .join("files")
}
pub(super) fn registered(store: &Dir, id: &str) -> Result<()> {
    let (entry, bytes) = files::read(store, Path::new(&format!("registered-{id}")))?;
    if bytes != id.as_bytes() || entry.mode != 0o444 {
        return Err(Error::Integrity);
    }
    Ok(())
}
pub(super) fn reserve(store: &Dir, id: &str) -> Result<bool> {
    let marker = format!("registered-{id}");
    if store.symlink_metadata(&marker).is_ok() {
        registered(store, id)?;
        return Ok(false);
    }
    match store.symlink_metadata(id) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        _ => return Err(Error::Integrity),
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = store.open_with(marker, &options)?;
    file.write_all(id.as_bytes())?;
    modes::file(&file, 0o444)?;
    filesystem::sync(store)?;
    Ok(true)
}
