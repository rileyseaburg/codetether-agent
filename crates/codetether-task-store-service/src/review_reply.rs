//! Decode the independent helper's versioned outcome, never the worker's claim.
use anyhow::{Context, Result, ensure};
use codetether_review_coordinator::Outcome;
use std::process::Output;

pub(super) fn parse(output: Output) -> Result<Outcome> {
    ensure!(
        output.status.success(),
        "TASK_VERIFIER_UNAVAILABLE: reviewer failed"
    );
    let reply: serde_json::Value = serde_json::from_slice(&output.stdout)
        .context("TASK_VERIFIER_UNAVAILABLE: invalid reviewer response")?;
    ensure!(
        reply["version"] == 2,
        "TASK_VERIFIER_UNAVAILABLE: incompatible helper"
    );
    ensure!(
        reply["unavailable"].as_bool() == Some(false),
        "TASK_VERIFIER_UNAVAILABLE: independent review unavailable"
    );
    let accepted = reply["accepted"]
        .as_bool()
        .context("TASK_VERIFIER_UNAVAILABLE: missing decision")?;
    let report = reply["report"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .context("TASK_VERIFIER_UNAVAILABLE: missing report")?;
    let identity = reply["identity"]
        .as_str()
        .filter(|value| !value.trim().is_empty() && value.len() <= 1024)
        .context("TASK_VERIFIER_UNAVAILABLE: missing resolved identity")?;
    Ok(Outcome {
        accepted,
        report: report.into(),
        identity: identity.into(),
    })
}
