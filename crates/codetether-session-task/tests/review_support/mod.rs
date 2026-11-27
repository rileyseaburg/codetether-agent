//! Explicitly opted-in test runtime; no production capability is advertised.
use codetether_goal_core::{Task, TaskLog, review::ReviewRecord};
use codetether_review_coordinator::{Coordinator, Limits, Outcome, Runner};
use codetether_session_task::{Host, ReviewContext};
use codetether_tool_core::ToolResult;
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::Duration,
};
pub struct Slow;
#[async_trait::async_trait]
impl Runner for Slow {
    async fn snapshot(&self, _: &ReviewRecord) -> anyhow::Result<String> {
        Ok("test-snapshot".into())
    }
    async fn verify(&self, _: &Task, _: &ReviewRecord) -> anyhow::Result<Outcome> {
        tokio::time::sleep(Duration::from_secs(1)).await;
        Ok(Outcome {
            accepted: true,
            report: "fixture accepted".into(),
            identity: "test-reviewer".into(),
        })
    }
}
#[async_trait::async_trait]
impl Host for Slow {
    fn log_path(_: &str) -> anyhow::Result<PathBuf> {
        unreachable!()
    }
    async fn complete_goal(
        _: String,
        _: Option<String>,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<ToolResult> {
        unreachable!()
    }
    async fn verify_task(
        _: &Task,
        _: &str,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<ToolResult> {
        tokio::time::sleep(Duration::from_secs(1)).await;
        Ok(ToolResult::success("independently accepted"))
    }
    async fn review_context(
        log: &TaskLog,
        _: Option<&str>,
    ) -> anyhow::Result<Option<ReviewContext>> {
        static OWNER: OnceLock<Coordinator> = OnceLock::new();
        Ok(Some(ReviewContext {
            coordinator: OWNER
                .get_or_init(|| Coordinator::new(Arc::new(Slow), Limits::default()))
                .clone(),
            workspace: log.path().parent().unwrap().to_path_buf(),
            session_id: log.path().display().to_string(),
            policy: "test-v2".into(),
            deadline_ms: 4_000_000_000_000,
        }))
    }
}
pub async fn setup() -> (tempfile::TempDir, TaskLog) {
    let dir = tempfile::tempdir().unwrap();
    let log = TaskLog::local(dir.path().join("task.jsonl"));
    codetether_session_task::dispatch::<Slow>(
        &log,
        serde_json::json!({"action":"task_add","id":"t","content":"verify"}),
    )
    .await
    .unwrap();
    (dir, log)
}
pub fn request() -> serde_json::Value {
    serde_json::json!({"action":"task_status", "id":"t", "status":"done", "note":"evidence",
        "request_id":"request", "expected_revision":1, "__ct_task_review_protocol":"task-review-v2"})
}
