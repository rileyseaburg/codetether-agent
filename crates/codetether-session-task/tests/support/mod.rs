use codetether_session_task::Host;
use codetether_tool_core::ToolResult;
use std::path::PathBuf;
pub struct Review;
#[async_trait::async_trait]
impl Host for Review {
    fn log_path(_: &str) -> anyhow::Result<PathBuf> {
        unreachable!()
    }
    async fn complete_goal(
        _: String,
        _: Option<String>,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<ToolResult> {
        panic!("must not complete goal")
    }
    async fn verify_task(
        task: &codetether_goal_core::Task,
        evidence: &str,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<ToolResult> {
        assert_eq!(task.content, "Verify photo-triggered approval");
        match evidence {
            "photo test passed" => Ok(ToolResult::success("independent review passed")),
            "offline" => anyhow::bail!("verifier unavailable"),
            _ => Ok(ToolResult::error("test did not include a photo")),
        }
    }
}
pub async fn call(
    log: &codetether_goal_core::TaskLog,
    args: serde_json::Value,
) -> anyhow::Result<ToolResult> {
    codetether_session_task::dispatch::<Review>(log, args).await
}
