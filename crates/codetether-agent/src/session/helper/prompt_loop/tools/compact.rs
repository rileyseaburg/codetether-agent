//! Avoid sending the entire description catalog back through local inference.
use codetether_provider_core::ToolDefinition;
use serde_json::{Value, json};

pub(super) fn names(tools: &[ToolDefinition], input: &Value) -> Option<String> {
    let field = |key: &str| {
        input
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
    };
    if !field("tool").is_empty() || !matches!(field("query"), "" | "*") {
        return None;
    }
    let mut names: Vec<_> = tools.iter().map(|tool| tool.name.as_str()).collect();
    names.sort_unstable();
    Some(json!({
        "mode": "names",
        "count": names.len(),
        "tools": names,
        "hint": "Use list_tools with tool set to an exact name to activate it, or query to search descriptions."
    }).to_string())
}

#[test]
fn broad_catalog_omits_descriptions_without_changing_lookups() {
    let tools = [ToolDefinition {
        name: "read".into(),
        description: "long explanation".into(),
        parameters: json!({}),
    }];
    for args in [json!({}), json!({"query":" * "})] {
        let result = names(&tools, &args).unwrap();
        assert!(result.contains("read"));
        assert!(!result.contains("long explanation"));
    }
    assert!(names(&tools, &json!({"query":"files"})).is_none());
    assert!(names(&tools, &json!({"tool":"read"})).is_none());
}
