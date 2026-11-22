use codetether_mcp_protocol::{ResourceMetadata, ToolMetadata};
use serde_json::{from_value, json, to_value};
use std::time::{Duration, SystemTime};

#[test]
fn tool_metadata_constructor_and_builders_preserve_values() {
    let before = SystemTime::now();
    let tool = ToolMetadata::new("echo".into(), None, json!({"type":"object"}));
    assert!(tool.registered_at >= before && tool.registered_at <= SystemTime::now());
    assert!(tool.endpoint.is_none() && tool.metadata.is_none());
    let tool = tool
        .with_endpoint("old".into())
        .with_endpoint("new".into())
        .with_metadata(json!(1))
        .with_metadata(json!({"new":true}));
    assert_eq!(tool.endpoint.as_deref(), Some("new"));
    assert_eq!(tool.metadata, Some(json!({"new":true})));
}

#[test]
fn metadata_wire_format_keeps_snake_case_nulls_and_system_time() {
    let mut tool = ToolMetadata::new("echo".into(), None, json!({}));
    tool.registered_at = SystemTime::UNIX_EPOCH + Duration::new(123, 456);
    let wire = json!({"name":"echo","description":null,"input_schema":{},
        "endpoint":null,"metadata":null,"registered_at":{"secs_since_epoch":123,"nanos_since_epoch":456}});
    assert_eq!(to_value(&tool).unwrap(), wire);
    let decoded: ToolMetadata = from_value(wire).unwrap();
    assert_eq!(decoded.registered_at, tool.registered_at);
}

#[test]
fn resource_metadata_constructor_and_timestamp_roundtrip() {
    let before = SystemTime::now();
    let mut resource = ResourceMetadata::new("file:///x".into(), "x".into(), None, None);
    assert!(resource.registered_at >= before && resource.registered_at <= SystemTime::now());
    assert_eq!(resource.uri, "file:///x");
    resource.registered_at = SystemTime::UNIX_EPOCH;
    let wire = json!({"uri":"file:///x","name":"x","description":null,
        "mime_type":null,"registered_at":{"secs_since_epoch":0,"nanos_since_epoch":0}});
    assert_eq!(to_value(&resource).unwrap(), wire);
    let decoded: ResourceMetadata = from_value(wire).unwrap();
    assert_eq!(decoded.registered_at, resource.registered_at);
}
