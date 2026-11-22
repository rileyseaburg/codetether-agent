use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn capabilities_retain_snake_case_defaults_and_empty_markers() {
    assert_eq!(to_value(ClientCapabilities::default()).unwrap(), json!({}));
    assert_eq!(to_value(ServerCapabilities::default()).unwrap(), json!({}));
    assert_eq!(
        to_value(RootsCapability::default()).unwrap(),
        json!({"list_changed":false})
    );
    assert_eq!(
        to_value(ToolsCapability::default()).unwrap(),
        json!({"list_changed":false})
    );
    assert_eq!(
        to_value(PromptsCapability::default()).unwrap(),
        json!({"list_changed":false})
    );
    assert_eq!(
        to_value(ResourcesCapability::default()).unwrap(),
        json!({"subscribe":false,"list_changed":false})
    );
    assert_eq!(to_value(SamplingCapability {}).unwrap(), json!({}));
    assert_eq!(to_value(LoggingCapability {}).unwrap(), json!({}));
    let roots: RootsCapability = from_value(json!({"listChanged":true})).unwrap();
    assert!(!roots.list_changed);
    let resources: ResourcesCapability = from_value(json!({})).unwrap();
    assert!(!resources.subscribe);
    assert!(!resources.list_changed);
}

#[test]
fn populated_capabilities_roundtrip_without_wire_name_changes() {
    let client = json!({"roots":{"list_changed":true},"sampling":{}});
    let value: ClientCapabilities = from_value(client.clone()).unwrap();
    assert_eq!(to_value(value).unwrap(), client);
    let server = json!({"tools":{"list_changed":true},"resources":{"subscribe":true,"list_changed":false},"prompts":{"list_changed":true},"logging":{}});
    let value: ServerCapabilities = from_value(server.clone()).unwrap();
    assert_eq!(to_value(value).unwrap(), server);
}
