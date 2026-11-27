//! Open a single component relative to a pinned directory, never follow links.
use crate::{Error, Result};
use cap_std::fs::{Dir, File};
use std::path::Path;

#[cfg(unix)]
pub(crate) fn open(dir: &Dir, name: &Path, directory: bool) -> Result<File> {
    use std::{
        ffi::CString,
        os::{
            fd::{AsRawFd, FromRawFd},
            unix::ffi::OsStrExt,
        },
        path::Component,
    };
    let mut components = name.components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err(Error::InvalidInput);
    }
    let name = CString::new(name.as_os_str().as_bytes()).map_err(|_| Error::InvalidInput)?;
    let flags = libc::O_RDONLY
        | libc::O_NOFOLLOW
        | libc::O_NONBLOCK
        | libc::O_CLOEXEC
        | if directory { libc::O_DIRECTORY } else { 0 };
    // SAFETY: dir stays alive, name is NUL-terminated, and no creation mode is needed.
    // Unlike cap-std's default open policy, this never retries by following a symlink.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), name.as_ptr(), flags) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: openat returned a fresh descriptor; ownership transfers exactly once.
    let file = File::from_std(unsafe { std::fs::File::from_raw_fd(fd) });
    let metadata = file.metadata()?;
    if metadata.is_dir() != directory || (!directory && !metadata.is_file()) {
        return Err(Error::InvalidInput);
    }
    Ok(file)
}

#[cfg(not(unix))]
pub(super) fn open(_: &Dir, _: &Path, _: bool) -> Result<File> {
    Err(Error::InvalidInput)
}
