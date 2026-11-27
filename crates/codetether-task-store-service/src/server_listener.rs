//! Bind only within the administrator-owned runtime directory.
use anyhow::Result;
use std::{
    os::unix::{
        fs::{FileTypeExt, PermissionsExt},
        net::UnixListener,
    },
    path::Path,
};
pub(super) fn bind(socket: &Path) -> Result<UnixListener> {
    if let Ok(metadata) = std::fs::symlink_metadata(socket) {
        anyhow::ensure!(
            metadata.file_type().is_socket(),
            "socket path is not a socket"
        );
        anyhow::ensure!(
            std::os::unix::net::UnixStream::connect(socket).is_err(),
            "service already running"
        );
        std::fs::remove_file(socket)?;
    }
    let listener = UnixListener::bind(socket)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}
