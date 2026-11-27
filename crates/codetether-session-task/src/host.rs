//! Application-specific session path and independent-verifier bindings.
use anyhow::Result;
use async_trait::async_trait;
use codetether_tool_core::ToolResult;
use std::path::PathBuf;
/// Application services required by the legacy session-task tool.
///
/// # Implementors
/// Resolve the canonical session journal and forward completion requests to
/// the existing independent goal-verification path.
#[async_trait]
pub trait Host: Send + Sync {
    /// Resolve the session journal path without opening or mutating it.
    /// # Errors
    /// Returns invalid-session or storage-location errors.
    fn log_path(session_id: &str) -> Result<PathBuf>;
    /// Resolve an authenticated runtime-owned v2 context. Never use model
    /// arguments to select workspace, policy, owner, or spending deadline.
    /// Return None until clients, controls and storage support the protocol.
    /// # Errors
    /// Returns authorization/availability errors without local fallback.
    async fn review_context(
        _log: &codetether_goal_core::TaskLog,
        _session_id: Option<&str>,
    ) -> Result<Option<crate::ReviewContext>> {
        Ok(None)
    }

    /// Resolve execution authority after runtime/client negotiation.
    /// Protected hosts must authenticate session and journal ownership before
    /// returning `Protected`; the request's protocol marker is not permission.
    /// The default preserves existing disabled/native host behavior.
    /// # Errors
    /// Returns authorization or availability errors, never a local fallback.
    async fn review_authority(
        log: &codetether_goal_core::TaskLog,
        session_id: Option<&str>,
    ) -> Result<Option<crate::ReviewAuthority>> {
        Ok(Self::review_context(log, session_id)
            .await?
            .map(crate::ReviewAuthority::Native))
    }

    /// Independently review a saved task against the worker’s evidence.
    /// Returns success only for a verified completion; failures leave it open.
    /// # Errors
    /// Propagates verifier execution failures. Hosts without a verifier fail closed.
    async fn verify_task(
        _task: &codetether_goal_core::Task,
        _evidence: &str,
        _model: Option<String>,
        _workspace: Option<String>,
    ) -> Result<ToolResult> {
        Ok(ToolResult::error(
            "TASK_VERIFIER_UNAVAILABLE: task remains open",
        ))
    }
    /// Verify a legacy request to complete the session goal.
    /// # Errors
    /// Returns errors from the independent goal update/verifier.
    async fn complete_goal(
        evidence: String,
        session_id: Option<String>,
        current_model: Option<String>,
        workspace: Option<String>,
    ) -> Result<ToolResult>;
}
