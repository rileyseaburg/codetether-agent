//! Bounded framing and structured refusal for a single authenticated request.
use crate::{Reviewer, Store};
use anyhow::{Result, ensure};
use codetether_task_store_client::{Request, Response};
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    time::Duration,
};

pub(super) fn handle(
    mut stream: UnixStream,
    uid: u32,
    store: &Store,
    reviewer: &impl Reviewer,
) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let result = (|| -> Result<Response> {
        let mut input = Vec::new();
        (&mut stream).take(1_048_577).read_to_end(&mut input)?;
        ensure!(input.len() <= 1_048_576, "request too large");
        let request: Request = serde_json::from_slice(&input)?;
        store.handle(uid, request, reviewer)
    })();
    let reply = result.unwrap_or_else(|error| Response {
        error: Some(error.to_string()),
        ..Response::default()
    });
    let bytes = serde_json::to_vec(&reply)?;
    ensure!(bytes.len() <= 16_777_216, "response too large");
    stream.write_all(&bytes)?;
    Ok(())
}
