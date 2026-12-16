//! Return instructions with a source path for resolving bundled references.
use super::{load, roots::Scope};
use codetether_tool_core::ToolResult;
use serde_json::json;

pub(super) fn load_result(scope: &Scope, name: &str) -> ToolResult {
    match load::load(scope, name) {
        Ok((skill, body)) => {
            let path = skill.path.display();
            let mode = if skill.manual {
                " [manual, explicit request only]"
            } else {
                ""
            };
            ToolResult::success(format!(
                "=== Skill: {name} ==={mode}\nSource: {path}\n\n{body}"
            ))
            .with_metadata("skill_name", json!(name))
            .with_metadata("path", json!(path.to_string()))
            .with_metadata("manual", json!(skill.manual))
            .truncate_to(codetether_tool_core::tool_output_budget())
        }
        Err(error) => ToolResult::error(format!("Failed to load skill: {error}")),
    }
}
