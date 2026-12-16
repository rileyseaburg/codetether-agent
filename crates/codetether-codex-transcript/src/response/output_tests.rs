//! Unit tests for `function_call_output` response-item parsing.
use super::parse_function_output_item;
use codetether_provider_core::{ContentPart, Role};
use serde_json::json;

#[test]
fn parses_function_call_output_with_call_id() {
    let message = parse_function_output_item(json!({
        "type": "function_call_output",
        "id": "fco_123",
        "call_id": "call_1",
        "output": "ok"
    }))
    .expect("parse")
    .expect("message");

    assert_eq!(message.role, Role::Tool);
    assert!(matches!(
        &message.content[..],
        [ContentPart::ToolResult { tool_call_id, content }]
            if tool_call_id == "call_1" && content == "ok"
    ));
}

#[test]
fn skips_additional_context_output_without_call_id() {
    let message = parse_function_output_item(json!({
        "type": "function_call_output",
        "id": "fco_01a23489-3894-7dd1-b8a7-1db554390d07",
        "name": "ide_context",
        "namespace": "agent",
        "output": "# Context from my IDE setup:\n"
    }))
    .expect("should not fail when call_id is absent");

    assert!(message.is_none());
}

#[test]
fn skips_function_call_output_with_empty_call_id() {
    let message = parse_function_output_item(json!({
        "type": "function_call_output",
        "call_id": "",
        "output": "ignored"
    }))
    .expect("parse");

    assert!(message.is_none());
}

#[test]
fn defaults_missing_output_to_empty_string() {
    let message = parse_function_output_item(json!({
        "type": "function_call_output",
        "call_id": "call_2"
    }))
    .expect("parse")
    .expect("message");

    assert!(matches!(
        &message.content[..],
        [ContentPart::ToolResult { tool_call_id, content }]
            if tool_call_id == "call_2" && content.is_empty()
    ));
}
