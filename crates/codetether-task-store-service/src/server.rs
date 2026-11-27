//! Authenticated Unix service with bounded concurrent connections.
use crate::{Store, review::CommandReviewer};
use anyhow::Result;
use std::{io::Write, path::Path, sync::mpsc::TrySendError};
#[cfg(test)]
#[path = "server_concurrency_tests.rs"]
mod concurrency_tests;
#[path = "server_connection.rs"]
mod connection;
#[path = "server_dispatch.rs"]
mod dispatch;
#[path = "server_listener.rs"]
mod listener;
#[path = "server_peer.rs"]
mod peer;
#[path = "server_privileges.rs"]
mod privileges;

/// Serve authenticated task requests without holding locks across review execution.
/// # Arguments
/// `socket` is service-owned; `uid` is the permitted runtime identity.
/// `store` owns journals and `reviewer` is the administrator-configured verifier.
/// # Returns
/// Runs until listener/worker failure.
/// # Errors
/// Returns bind, accept, or worker-pool failure; individual requests are bounded.
/// # Examples
/// ```no_run
/// # fn example(store: codetether_task_store_service::Store, reviewer: codetether_task_store_service::review::CommandReviewer) -> anyhow::Result<()> {
/// codetether_task_store_service::server::serve(std::path::Path::new("/run/tasks/socket"), 1000, store, reviewer)
/// # }
/// ```
pub fn serve(socket: &Path, uid: u32, store: Store, reviewer: CommandReviewer) -> Result<()> {
    let listener = listener::bind(socket)?;
    let workers = dispatch::workers(uid, store, reviewer);
    for stream in listener.incoming() {
        let stream = stream?;
        if let Err(error) = peer::authorize(&stream, uid) {
            reject(stream, &error.to_string());
            continue;
        }
        match workers.try_send(stream) {
            Ok(()) => {}
            Err(TrySendError::Full(stream)) => reject(stream, "TASK_STORE_BUSY"),
            Err(TrySendError::Disconnected(_)) => anyhow::bail!("task-store workers unavailable"),
        }
    }
    Ok(())
}

fn reject(mut stream: std::os::unix::net::UnixStream, error: &str) {
    let reply = codetether_task_store_client::Response {
        error: Some(error.into()),
        ..Default::default()
    };
    if let Ok(bytes) = serde_json::to_vec(&reply) {
        let _ = stream.write_all(&bytes);
    }
}
