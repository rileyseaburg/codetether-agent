//! Tool registry metadata and list/load action dispatch.
use super::{SkillTool, list_action, load_action};
use anyhow::Result;
use async_trait::async_trait;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::Value;

#[async_trait]
impl Tool for SkillTool {
    fn id(&self) -> &str {
        "skill"
    }

    fn name(&self) -> &str {
        "Skill"
    }

    fn description(&self) -> &str {
        self.summary()
    }

    fn parameters(&self) -> Value {
        super::schema::parameters()
    }

    async fn execute(&self, args: Value) -> Result<ToolResult> {
        let scope = self.scope.clone();
        Ok(
            tokio::task::spawn_blocking(move || match args["action"].as_str() {
                Some("list") => list_action::list(&scope, args["query"].as_str().unwrap_or("")),
                Some("load") => match args["skill_name"].as_str().map(str::trim) {
                    Some(name) if !name.is_empty() => load_action::load_result(&scope, name),
                    _ => ToolResult::error("skill_name is required for 'load'"),
                },
                _ => ToolResult::error("Use action 'list' or 'load'."),
            })
            .await?,
        )
    }
}
