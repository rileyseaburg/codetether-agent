//! Obtain caller identity from the kernel, never from JSON fields.
use anyhow::{Result, ensure};
use std::os::{fd::AsRawFd, unix::net::UnixStream};

pub(super) fn authorize(stream: &UnixStream, expected: u32) -> Result<u32> {
    let mut credentials: libc::ucred = unsafe { std::mem::zeroed() };
    let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: the descriptor is live and both output buffers have the declared size.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut credentials as *mut libc::ucred).cast(),
            &mut length,
        )
    };
    ensure!(result == 0, "cannot authenticate task-store peer");
    ensure!(
        credentials.uid == expected,
        "task-store client UID is not authorized"
    );
    let status = std::fs::read_to_string(format!("/proc/{}/status", credentials.pid))?;
    super::privileges::check(&status)?;
    Ok(credentials.uid)
}
