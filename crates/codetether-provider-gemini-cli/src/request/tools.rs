//! Convert `ToolDefinition` items into Gemini `functionDeclarations`.
use codetether_provider_core::ToolDefinition;
use serde_json::{Value, json};

pub(crate) fn convert_tools(tools: &[ToolDefinition]) -> Option<Value> {
    if tools.is_empty() {
        return None;
    }
    let decls: Vec<Value> = tools
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "parameters": sanitize_schema(&t.parameters),
            })
        })
        .collect();
    Some(json!([{ "functionDeclarations": decls }]))
}

fn sanitize_schema(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, _)| {
                    !matches!(key.as_str(), "examples" | "$schema" | "$id" | "default")
                })
                .map(|(key, value)| (key.clone(), sanitize_schema(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(sanitize_schema).collect()),
        other => other.clone(),
    }
}
