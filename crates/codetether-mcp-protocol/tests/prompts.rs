use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn prompt_defaults_preserve_vector_omission_and_null_arguments() {
    let prompt: McpPrompt = from_value(json!({"name":"greet"})).unwrap();
    assert!(prompt.arguments.is_empty() && prompt.description.is_none());
    assert_eq!(to_value(prompt).unwrap(), json!({"name":"greet"}));
    let argument: PromptArgument = from_value(json!({"name":"who"})).unwrap();
    assert!(!argument.required && argument.description.is_none());
    assert_eq!(
        to_value(argument).unwrap(),
        json!({"name":"who","required":false})
    );
    let params: GetPromptParams = from_value(json!({"name":"greet"})).unwrap();
    assert!(params.arguments.is_null());
    assert_eq!(
        to_value(params).unwrap(),
        json!({"name":"greet","arguments":null})
    );
    let reply: GetPromptResult = from_value(json!({"messages":[]})).unwrap();
    assert!(reply.description.is_none());
    assert_eq!(to_value(reply).unwrap(), json!({"messages":[]}));
}

#[test]
fn prompt_catalog_and_arguments_roundtrip() {
    let wire = json!({"prompts":[{"name":"greet","description":"greeting","arguments":[{"name":"who","description":"person","required":true}]}],"nextCursor":"next"});
    let result: ListPromptsResult = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(result).unwrap(), wire);
    let wire = json!({"name":"greet","arguments":{"who":"world"}});
    let params: GetPromptParams = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(params).unwrap(), wire);
}
