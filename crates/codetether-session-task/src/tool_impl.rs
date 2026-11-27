//! Session task tool identity, schema and journal dispatch.
use crate::{Host, SessionTaskTool, params::Params};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use codetether_goal_core::TaskLog;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::Value;

#[async_trait]
impl<H: Host> Tool for SessionTaskTool<H> {
    fn id(&self) -> &str {
        "session_task"
    }
    fn name(&self) -> &str {
        "Session Tasks"
    }
    fn description(&self) -> &str {
        if self.review_wait.is_some() {
            return crate::tool_wait::DESCRIPTION;
        }
        crate::tool_description::value(self.review_v2)
    }
    fn parameters(&self) -> Value {
        if self.review_v2 && self.review_wait.is_none() {
            crate::schema_v2::value()
        } else {
            crate::schema::value()
        }
    }

    async fn execute(&self, params: Value) -> Result<ToolResult> {
        if let Some(refused) = crate::budget_refusal(&params) {
            return Ok(refused);
        }
        let mut p: Params = serde_json::from_value(params)?;
        let sid = p
            .ct_session_id
            .clone()
            .or_else(|| std::env::var("CODETETHER_SESSION_ID").ok())
            .ok_or_else(|| anyhow!("session id not available; cannot locate task log"))?;
        crate::contract_input::bind(self.review_v2, &sid, &mut p)?;
        let log = TaskLog::at(H::log_path(&sid)?);
        if let Some(wait) = self.review_wait {
            anyhow::ensure!(
                !matches!(p.action.as_str(), "review_status" | "review_cancel"),
                "REVIEW_CONTROL_REQUIRES_V2_CLIENT"
            );
            if p.action == "task_status" && p.status.as_deref() == Some("done") {
                return crate::review_wait::run::<H>(&log, p, wait).await;
            }
        }
        crate::dispatch::run::<H>(&log, p).await
    }
}
