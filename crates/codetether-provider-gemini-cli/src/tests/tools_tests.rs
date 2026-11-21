//! Tests for Antigravity tool-schema sanitization.
use crate::request::convert_tools;
use codetether_provider_core::ToolDefinition;
use serde_json::json;

#[test]
fn strips_unsupported_json_schema_annotations_recursively() {
    let tools = vec![ToolDefinition {
        name: "fixture".into(),
        description: "fixture".into(),
        parameters: json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "examples": [{"value": 1}],
            "properties": {
                "value": {
                    "type": "string",
                    "examples": ["one"],
                    "default": "one"
                }
            }
        }),
    }];
    let encoded = convert_tools(&tools).unwrap();
    let schema = &encoded[0]["functionDeclarations"][0]["parameters"];
    assert!(schema.get("examples").is_none());
    assert!(schema.get("$schema").is_none());
    assert!(schema["properties"]["value"].get("examples").is_none());
    assert!(schema["properties"]["value"].get("default").is_none());
    assert_eq!(schema["properties"]["value"]["type"], "string");
}
