//! Construct the confined verifier subprocess.
use crate::review::CommandReviewer;
use std::process::{Command, Stdio};
pub(super) fn command(config: &CommandReviewer) -> Command {
    command_in(config, None)
}
pub(super) fn command_in(config: &CommandReviewer, snapshot: Option<&std::path::Path>) -> Command {
    let mut command = Command::new("/usr/bin/timeout");
    command
        .args([
            "--kill-after=5s",
            "120s",
            "/usr/bin/bwrap",
            "--die-with-parent",
            "--unshare-pid",
            "--unshare-ipc",
            "--unshare-uts",
            "--ro-bind",
            "/",
            "/",
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--tmpfs",
            "/tmp",
            "--tmpfs",
        ])
        .arg(&config.store)
        .args([
            "--tmpfs",
            "/etc/codetether",
            "--setenv",
            "HOME",
            "/tmp",
            "--setenv",
            "CODETETHER_DATA_DIR",
            "/tmp/codetether-review",
            "--setenv",
            "CARGO_TARGET_DIR",
            "/tmp/codetether-review-target",
        ]);
    if let Some(snapshot) = snapshot {
        command
            .arg("--ro-bind")
            .arg(snapshot)
            .arg(&config.workspace);
    }
    command
        .arg("--chdir")
        .arg(&config.workspace)
        .arg("--")
        .arg(&config.executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}
