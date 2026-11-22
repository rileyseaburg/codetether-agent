use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn initialize_messages_use_camel_case_and_required_capabilities() {
    let request = json!({"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"client","version":"1"}});
    let value: InitializeParams = from_value(request.clone()).unwrap();
    assert_eq!(value.protocol_version, PROTOCOL_VERSION);
    assert_eq!(to_value(value).unwrap(), request);
    let reply = json!({"protocolVersion":"2024-11-05","capabilities":{},"serverInfo":{"name":"server","version":"2"},"instructions":"welcome"});
    let value: InitializeResult = from_value(reply.clone()).unwrap();
    assert_eq!(value.instructions.as_deref(), Some("welcome"));
    assert_eq!(to_value(value).unwrap(), reply);
}

#[test]
fn initialize_optional_instructions_are_omitted_not_required() {
    let reply = json!({"protocolVersion":"other","capabilities":{},"serverInfo":{"name":"x","version":"0"}});
    let value: InitializeResult = from_value(reply.clone()).unwrap();
    assert!(value.instructions.is_none());
    assert_eq!(to_value(value).unwrap(), reply);
    assert!(
        from_value::<InitializeParams>(
            json!({"protocolVersion":"x","clientInfo":{"name":"x","version":"0"}})
        )
        .is_err()
    );
}
