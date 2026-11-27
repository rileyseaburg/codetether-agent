//! Detach inherited control from stdin before any model-selected tool can run.
use anyhow::{Result, ensure};
use std::{
    io::Read,
    os::fd::{AsRawFd, FromRawFd},
};

pub(super) fn input() -> Result<(Vec<u8>, tokio::net::UnixStream)> {
    // SAFETY: fcntl duplicates the inherited descriptor; it does not alias Rust
    // ownership. CLOEXEC is set atomically before any provider/tool is started.
    let fd = unsafe { libc::fcntl(libc::STDIN_FILENO, libc::F_DUPFD_CLOEXEC, 3) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: the fresh descriptor is uniquely owned and immediately wrapped.
    let mut socket = unsafe { std::os::unix::net::UnixStream::from_raw_fd(fd) };
    let null = std::fs::File::open("/dev/null")?;
    // SAFETY: replace only this helper's inherited stdin before polling review
    // work. Tools receive /dev/null, never the parent's control endpoint.
    if unsafe { libc::dup2(null.as_raw_fd(), libc::STDIN_FILENO) } < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    socket.peer_addr()?;
    socket.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut header = [0; 4];
    socket.read_exact(&mut header)?;
    let length = usize::try_from(u32::from_be_bytes(header))?;
    ensure!(length <= 1_048_576, "review input too large");
    let mut bytes = vec![0; length];
    socket.read_exact(&mut bytes)?;
    socket.set_read_timeout(None)?;
    socket.set_nonblocking(true)?;
    Ok((bytes, tokio::net::UnixStream::from_std(socket)?))
}

// The transport descriptor is not exposed to model arguments or child process
// environments. Ordinary exec closes the duplicate, while replaced fd 0 refers
// only to /dev/null. No extra descriptor-preservation flag is needed in bwrap.
// A malformed/non-socket inherited stdin fails here before verifier creation.
// This bootstrap read is bounded; subsequent pause waits use the original
// parent deadline rather than a fresh per-step timeout.
