//! A task returning to identical fields must still invalidate its old review.
use codetether_goal_core::{SessionTaskStatus as S, TaskEvent, TaskLog, TaskState};
use codetether_session_task::{Host, dispatch};
use codetether_tool_core::ToolResult;
use std::path::PathBuf;
struct Aba;
#[async_trait::async_trait]
impl Host for Aba {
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
        _: &codetether_goal_core::Task,
        _: &str,
        _: Option<String>,
        workspace: Option<String>,
    ) -> anyhow::Result<ToolResult> {
        let log = TaskLog::local(PathBuf::from(workspace.unwrap()).join("tasks.jsonl"));
        for status in [S::Cancelled, S::Pending] {
            log.append(&TaskEvent::TaskStatus {
                at: chrono::Utc::now(),
                id: "t".into(),
                status,
                note: None,
            })
            .await?;
        }
        Ok(ToolResult::success("old snapshot accepted"))
    }
}
#[tokio::test]
async fn legacy_completion_rejects_aba_revision_even_with_identical_fields() {
    let dir = tempfile::tempdir().unwrap();
    let log = TaskLog::local(dir.path().join("tasks.jsonl"));
    dispatch::<Aba>(
        &log,
        serde_json::json!({"action":"task_add","id":"t","content":"verify"}),
    )
    .await
    .unwrap();
    let result = dispatch::<Aba>(&log, serde_json::json!({"action":"task_status","id":"t","status":"done","note":"evidence","__ct_parent_workspace":dir.path()})).await;
    assert!(
        !result.as_ref().is_ok_and(|r| r.success),
        "ABA changes granted stale completion"
    );
    assert_eq!(
        TaskState::from_log(&log.read_all().await.unwrap()).tasks["t"].status,
        S::Pending
    );
}
