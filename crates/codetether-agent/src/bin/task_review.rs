//! Private service helper: independently review a task using native providers.
use anyhow::Result;
use codetether_agent::tool::goal::verify::{LlmVerifier, Verdict};
use codetether_goal_core::Task;
use std::io::Write;
#[path = "task_review/parent.rs"]
mod parent;
#[path = "task_review/progress.rs"]
mod progress;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    task: Task,
    evidence: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let (input, channel) = parent::input()?;
    let request: Request = serde_json::from_slice(&input)?;
    let verifier = LlmVerifier {
        worker_model: None,
        workspace: std::env::current_dir()?,
    };
    let (verdict, identity, report) = parent::run(
        channel,
        progress::run(codetether_goal_verification::review_task(
            &verifier,
            &request.task,
            &request.evidence,
        )),
    )
    .await?;
    let response = serde_json::json!({
        "version": 2,
        "identity": identity,
        "unavailable": matches!(verdict, Verdict::Unavailable { .. }),
        "accepted": matches!(verdict, Verdict::Pass),
        "report": report
    });
    std::io::stdout().write_all(&serde_json::to_vec(&response)?)?;
    Ok(())
}
