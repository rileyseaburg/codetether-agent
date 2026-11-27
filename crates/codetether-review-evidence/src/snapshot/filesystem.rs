//! Capability-relative Unix operations; every component is opened no-follow.
pub(super) use super::open_handle::open;
use crate::Result;
use cap_std::fs::Dir;
use std::path::Path;

pub(super) fn child(dir: &Dir, name: &Path, create: bool) -> Result<Dir> {
    if create {
        match dir.create_dir(name) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(Dir::from_std_file(open(dir, name, true)?.into_std()))
}
pub(super) fn parent(dir: &Dir, path: &Path, create: bool) -> Result<Dir> {
    let mut current = dir.try_clone()?;
    if let Some(parent) = path.parent() {
        for name in parent.components() {
            current = child(&current, Path::new(name.as_os_str()), create)?;
        }
    }
    Ok(current)
}
pub(super) fn sync(dir: &Dir) -> Result<()> {
    Ok(dir.try_clone()?.into_std_file().sync_all()?)
}
