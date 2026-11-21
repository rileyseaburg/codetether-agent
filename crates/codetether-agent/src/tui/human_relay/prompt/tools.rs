//! Render tool definitions and `<tool_call>` markup instructions for Web AIs.

use codetether_provider_core::ToolDefinition;

pub(super) fn render_catalog(tools: &[ToolDefinition]) -> Option<String> {
    if tools.is_empty() {
        return None;
    }
    let mut lines = vec![
        "## Tool Calling Protocol".to_string(),
        "To invoke a tool, output one or more `<tool_call>` blocks containing valid JSON:"
            .to_string(),
        "<tool_call>\n{\"name\": \"tool_name\", \"arguments\": {\"key\": \"value\"}}\n</tool_call>"
            .to_string(),
        "Stop after emitting `<tool_call>` blocks so the user can paste back the tool results."
            .to_string(),
        String::new(),
        "Available tools:".to_string(),
    ];
    for tool in tools {
        let schema = serde_json::to_string(&tool.parameters).unwrap_or_else(|_| "{}".into());
        lines.push(format!(
            "- `{}`: {} | parameters: {}",
            tool.name,
            tool.description.trim(),
            schema
        ));
    }
    Some(lines.join("\n"))
}
