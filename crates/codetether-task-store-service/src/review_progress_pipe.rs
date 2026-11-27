//! Bounded helper telemetry; raw stderr never becomes user-visible progress.
use anyhow::{Result, ensure};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

pub(super) async fn read(stderr: tokio::process::ChildStderr) -> Result<()> {
    let route = codetether_tool_progress::current_metadata();
    let mut input = BufReader::new(stderr).take(1_048_577);
    let mut line = Vec::new();
    let mut total = 0;
    loop {
        line.clear();
        let count = input.read_until(b'\n', &mut line).await?;
        if count == 0 {
            return Ok(());
        }
        total += count;
        ensure!(total <= 1_048_576, "TASK_VERIFIER_PROGRESS_TOO_LARGE");
        if line.len() > 8192 {
            continue;
        }
        if let Some(json) = line.strip_prefix(b"CT_REVIEW_PROGRESS_V1 ")
            && let Ok(value) = serde_json::from_slice(json)
            && let Some(route) = &route
        {
            // The owning coordinator projects finite enums and counts only.
            route.send(value);
        }
    }
}
