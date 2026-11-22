use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn tool_discovery_preserves_schema_and_pagination() {
    let wire = json!({"tools":[{"name":"echo","description":"echo it","inputSchema":{"type":"object"}}],"nextCursor":"next"});
    let value: ListToolsResult = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(value).unwrap(), wire);
    let tool: McpTool = from_value(json!({"name":"x","inputSchema":{}})).unwrap();
    assert!(tool.description.is_none());
    assert_eq!(
        to_value(tool).unwrap(),
        json!({"name":"x","inputSchema":{}})
    );
    let empty: ListToolsResult = from_value(json!({"tools":[]})).unwrap();
    assert!(empty.next_cursor.is_none());
}

#[test]
fn tool_arguments_default_to_null_and_error_flag_defaults_to_false() {
    let args: CallToolParams = from_value(json!({"name":"echo"})).unwrap();
    assert!(args.arguments.is_null());
    assert_eq!(
        to_value(args).unwrap(),
        json!({"name":"echo","arguments":null})
    );
    let result: CallToolResult = from_value(json!({"content":[]})).unwrap();
    assert!(!result.is_error);
    assert_eq!(
        to_value(result).unwrap(),
        json!({"content":[],"isError":false})
    );
    let result: CallToolResult = from_value(json!({"content":[],"isError":true})).unwrap();
    assert!(result.is_error);
}
