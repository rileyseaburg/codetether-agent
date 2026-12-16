//! Small initial schema set with web research available without discovery.
use codetether_provider_core::ToolDefinition;

pub(super) fn retain_tools(definitions: Vec<ToolDefinition>) -> Vec<ToolDefinition> {
    definitions
        .into_iter()
        .filter(|tool| {
            matches!(
                tool.name.as_str(),
                "read"
                    | "list"
                    | "exec_command"
                    | "write_stdin"
                    | "apply_patch"
                    | "get_goal"
                    | "session_task"
                    | "skill"
                    | "question"
                    | "websearch"
                    | "webfetch"
            )
        })
        .collect()
}

pub(super) fn retain_qwen4_tools(definitions: Vec<ToolDefinition>) -> Vec<ToolDefinition> {
    definitions
        .into_iter()
        .filter_map(|mut tool| {
            tool.description = match tool.name.as_str() {
                "read" => "Read file lines (offset starts at 1).",
                "list" => "List a directory.",
                "exec_command" => "Run a command. Poll sessions with write_stdin.",
                "apply_patch" => "Apply a unified diff.",
                _ => return None,
            }
            .into();
            // Strip annotations only on advertised copies. Keep every field
            // for validation and ask-mode justification policy.
            if let Some(schema) = tool.parameters.as_object_mut() {
                schema.remove("example");
            }
            if let Some(fields) = tool
                .parameters
                .get_mut("properties")
                .and_then(serde_json::Value::as_object_mut)
            {
                for field in fields
                    .values_mut()
                    .filter_map(serde_json::Value::as_object_mut)
                {
                    field.remove("description");
                }
            }
            Some(tool)
        })
        .collect()
}
