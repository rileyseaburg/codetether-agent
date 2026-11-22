use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn resources_preserve_flattened_text_blob_and_camel_case_media_types() {
    for wire in [
        json!({"uri":"file:///x","text":"hello"}),
        json!({"uri":"file:///x","mimeType":"image/png","blob":"AA=="}),
    ] {
        let body: ResourceContents = from_value(wire.clone()).unwrap();
        assert_eq!(to_value(body).unwrap(), wire);
    }
    let body: ResourceContents = from_value(json!({"uri":"x","text":"t","blob":"b"})).unwrap();
    assert!(matches!(body.content, ResourceContent::Text { .. }));
    assert!(from_value::<ResourceContents>(json!({"uri":"x"})).is_err());
}

#[test]
fn resource_discovery_and_reading_preserve_required_fields_and_cursors() {
    let wire = json!({"resources":[{"uri":"x","name":"x","description":"d","mimeType":"text/plain"}],"nextCursor":"next"});
    let result: ListResourcesResult = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(result).unwrap(), wire);
    let resource: McpResource = from_value(json!({"uri":"x","name":"x"})).unwrap();
    assert!(resource.description.is_none() && resource.mime_type.is_none());
    assert_eq!(to_value(resource).unwrap(), json!({"uri":"x","name":"x"}));
    let result: ListResourcesResult = from_value(json!({"resources":[]})).unwrap();
    assert_eq!(to_value(result).unwrap(), json!({"resources":[]}));
    let params: ReadResourceParams = from_value(json!({"uri":"x"})).unwrap();
    assert_eq!(params.uri, "x");
    let reply: ReadResourceResult = from_value(json!({"contents":[]})).unwrap();
    assert!(reply.contents.is_empty());
}
