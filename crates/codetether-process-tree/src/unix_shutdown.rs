//! Checked signaling and observation of the configured Unix process group.
use super::Guard;
use std::io;
impl Guard {
    pub(crate) fn signal_shutdown(&self, child: Option<u32>) -> io::Result<i32> {
        let pid = self
            .pid
            .ok_or_else(|| io::Error::other("process group is no longer owned"))?;
        if child != u32::try_from(pid).ok() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "child does not match process guard",
            ));
        }
        // SAFETY: getpgid only observes the child identifier owned by the caller.
        let group = unsafe { libc::getpgid(pid) };
        if group != pid
            && !(group == -1 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "child was not configured in its own process group",
            ));
        }
        // SAFETY: negative PID addresses the validated process group.
        if unsafe { libc::kill(-pid, libc::SIGKILL) } != 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
        }
        Ok(pid)
    }
}
pub(crate) fn stopped(pid: i32) -> io::Result<bool> {
    // SAFETY: signal zero checks group existence without sending a signal.
    if unsafe { libc::kill(-pid, 0) } == 0 {
        return Ok(false);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        Ok(true)
    } else {
        Err(error)
    }
}
