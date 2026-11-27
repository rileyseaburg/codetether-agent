//! Bound the verifier and hide service storage even from verifier shell tools.
use crate::review::CommandReviewer;
use anyhow::{Context, Result};
use std::{io::Write, process::Output};

pub(super) fn run(config: &CommandReviewer, input: &[u8]) -> Result<Output> {
    let mut child = crate::review_spawn::command(config)
        .spawn()
        .context("TASK_VERIFIER_UNAVAILABLE: cannot start confined reviewer")?;
    let write = child
        .stdin
        .take()
        .context("reviewer stdin missing")?
        .write_all(input);
    if let Err(error) = write {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error.into());
    }
    Ok(child.wait_with_output()?)
}
