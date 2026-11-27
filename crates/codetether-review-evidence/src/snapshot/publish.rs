//! Copy once, fsync, seal, and publish the ready marker last.
use super::{Snapshot, descriptor::Captured, files, filesystem, modes, store, walk};
use crate::{Error, Result};
use std::path::Path;

pub(super) fn publish(root: &Path, input: &Captured) -> Result<Snapshot> {
    let digest = input.descriptor.digest()?;
    let id = digest.hex();
    let store = store::open(root, true)?;
    let result = Snapshot {
        root: root.to_owned(),
        workspace: store::path(root, &id),
        digest,
    };
    if !store::reserve(&store, &id)? {
        result.verify()?;
        return Ok(result);
    }
    store.create_dir(&id)?;
    let destination = filesystem::child(&store, Path::new(&id), false)?;
    destination.create_dir("files")?;
    let content = filesystem::child(&destination, Path::new("files"), false)?;
    for (path, bytes) in &input.bytes {
        files::write(&content, path, bytes, input.descriptor.files[path].mode)?;
    }
    walk::seal(&content, 0, &mut (4096 * 65))?;
    let descriptor = serde_json::to_vec(&input.descriptor)?;
    if descriptor.len() as u64 > files::MAX_FILE {
        return Err(Error::InvalidInput);
    }
    files::write(
        &destination,
        Path::new("descriptor.json"),
        &descriptor,
        0o444,
    )?;
    files::write(&destination, Path::new("ready"), id.as_bytes(), 0o444)?;
    modes::directory(&destination)?;
    filesystem::sync(&store)?;
    result.verify()?;
    Ok(result)
}
