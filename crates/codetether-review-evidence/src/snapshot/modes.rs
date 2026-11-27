//! Unix mode capture and read-only publication without granting new access.
use crate::{Error, Result};
use cap_std::fs::{Dir, File, Metadata};

#[cfg(unix)]
pub(super) fn get(metadata: &Metadata) -> Result<u32> {
    use cap_std::fs::PermissionsExt;
    let mode = metadata.permissions().mode();
    if mode & 0o7000 != 0 {
        return Err(Error::InvalidInput);
    }
    Ok(mode & 0o777)
}
#[cfg(not(unix))]
pub(super) fn get(_: &Metadata) -> Result<u32> {
    Err(Error::InvalidInput)
}

#[cfg(unix)]
pub(super) fn file(file: &File, mode: u32) -> Result<()> {
    use cap_std::fs::{Permissions, PermissionsExt};
    file.set_permissions(Permissions::from_mode(mode & 0o555))?;
    Ok(file.sync_all()?)
}
#[cfg(not(unix))]
pub(super) fn file(_: &File, _: u32) -> Result<()> {
    Err(Error::InvalidInput)
}

#[cfg(unix)]
pub(super) fn directory(dir: &Dir) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let file = dir.try_clone()?.into_std_file();
    file.set_permissions(std::fs::Permissions::from_mode(0o555))?;
    Ok(file.sync_all()?)
}
#[cfg(not(unix))]
pub(super) fn directory(_: &Dir) -> Result<()> {
    Err(Error::InvalidInput)
}

pub(super) fn readonly(dir: &Dir) -> Result<()> {
    if get(&dir.dir_metadata()?)? != 0o555 {
        return Err(Error::Integrity);
    }
    Ok(())
}
