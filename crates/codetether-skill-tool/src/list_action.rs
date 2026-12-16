//! Render the refreshed catalog, including the source of each winning skill.
use super::{catalog, roots::Scope};
use codetether_tool_core::ToolResult;
use std::fmt::Write;

pub(super) fn list(scope: &Scope, query: &str) -> ToolResult {
    let query = query.to_lowercase();
    let mut skills: Vec<_> = catalog::entries(scope).map(|(skill, _)| skill).collect();
    skills.retain(|skill| {
        skill.name.to_lowercase().contains(&query)
            || skill.description.to_lowercase().contains(&query)
    });
    if skills.is_empty() {
        return ToolResult::success(if query.is_empty() {
            "No skills found. Create .codetether/skills/<name>/SKILL.md or ~/.codetether/skills/<name>.md."
        } else {
            "No matching skills. Omit query to list all skills."
        });
    }
    let mut text = format!("Available skills ({}):", skills.len());
    skills.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    for skill in skills {
        let name = skill.name;
        let mode = if skill.manual { " [manual]" } else { "" };
        let _ = write!(
            text,
            "\n- {name}{mode} — {}\n  {}",
            skill.description,
            skill.path.display()
        );
    }
    ToolResult::success(text).truncate_to(codetether_tool_core::tool_output_budget())
}
