//! One bounded Unix-socket exchange per operation.
use crate::{Request, Response};
#[cfg(unix)]
use anyhow::{Context, ensure};
use anyhow::{Result, bail};
use std::path::Path;

/// Send one request to the protected service.
/// # Arguments
/// `socket` is the administrator-selected socket; `request` selects the journal.
/// # Returns
/// Validated service reply; storage refusals are errors.
/// # Errors
/// Returns connection, protocol, timeout or service errors. Never writes files.
/// # Examples
/// ```no_run
/// # fn example(request: codetether_task_store_client::Request) -> anyhow::Result<()> {
/// codetether_task_store_client::exchange(std::path::Path::new("/run/task-store/socket"), &request)?;
/// # Ok(()) }
/// ```
#[cfg(unix)]
pub fn exchange(socket: &Path, request: &Request) -> Result<Response> {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    let mut stream = UnixStream::connect(socket).context("protected task store unavailable")?;
    let wait_seconds = match &request.action {
        crate::Operation::Read | crate::Operation::Append { .. } => 150,
        crate::Operation::Capabilities { .. }
        | crate::Operation::ReviewSubmit { .. }
        | crate::Operation::ReviewStatus { .. }
        | crate::Operation::ReviewCancel { .. } => 5,
    };
    stream.set_read_timeout(Some(std::time::Duration::from_secs(wait_seconds)))?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut bytes = serde_json::to_vec(request)?;
    ensure!(bytes.len() < 1_048_576, "task-store request too large");
    ensure!(
        !matches!(&request.action, crate::Operation::ReviewSubmit { .. }) || bytes.len() <= 65_536,
        "REVIEW_REQUEST_TOO_LARGE"
    );
    bytes.push(b'\n');
    stream.write_all(&bytes)?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut reply = Vec::new();
    stream.take(16_777_217).read_to_end(&mut reply).context(
        "task-store response unavailable; a sent mutation may have been accepted; \
         retry review submissions only with the original request_id",
    )?;
    ensure!(reply.len() <= 16_777_216, "task-store response too large");
    let response: Response = serde_json::from_slice(&reply)?;
    if let Some(error) = &response.error {
        bail!("protected task store: {error}");
    }
    Ok(response)
}

/// Unsupported platforms refuse protected storage rather than bypassing it.
#[cfg(not(unix))]
pub fn exchange(_: &Path, _: &Request) -> Result<Response> {
    bail!("protected task storage requires a Unix service host")
}
