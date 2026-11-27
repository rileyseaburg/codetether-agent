//! Preserve canonical task journal paths and independent goal verification.
use crate::{Host, VerifierFactory};
use anyhow::Result;
use codetether_tool_core::ToolResult;
use std::path::PathBuf;
#[async_trait::async_trait]
impl<F: VerifierFactory> codetether_session_task::Host for Host<F> {
    fn log_path(session_id: &str) -> Result<PathBuf> {
        codetether_native_goals::task_log_path(session_id)
    }
    async fn review_authority(
        log: &codetether_goal_core::TaskLog,
        session_id: Option<&str>,
    ) -> Result<Option<codetether_session_task::ReviewAuthority>> {
        crate::review_authority::resolve(log, session_id)
    }
    async fn verify_task(
        task: &codetether_goal_core::Task,
        evidence: &str,
        model: Option<String>,
        workspace: Option<String>,
    ) -> Result<ToolResult> {
        super::task_review::verify::<F>(task, evidence, model, workspace).await
    }
    async fn complete_goal(
        evidence: String,
        session_id: Option<String>,
        current_model: Option<String>,
        workspace: Option<String>,
    ) -> Result<ToolResult> {
        let args = codetether_goal_tools::UpdateArgs {
            status: "complete".to_string(),
            evidence,
            blocker: None,
            blocker_kind: None,
            session_id,
            current_model,
            workspace,
        };
        codetether_goal_tools::update::<Self>(args).await
    }
}
