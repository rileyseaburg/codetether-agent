use codetether_mcp_protocol::ToolContent;
use serde_json::{from_value, json, to_value};

#[test]
fn tool_content_roundtrips_all_tags_and_embedded_resources() {
    for wire in [
        json!({"type":"text","text":"hello"}),
        json!({"type":"image","data":"AA==","mimeType":"image/png"}),
        json!({"type":"resource","resource":{"uri":"file:///x","text":"hi","mimeType":"text/plain"}}),
    ] {
        let content: ToolContent = from_value(wire.clone()).unwrap();
        assert_eq!(to_value(content).unwrap(), wire);
    }
}

#[test]
fn legacy_image_key_is_accepted_but_never_emitted() {
    let content: ToolContent =
        from_value(json!({"type":"image","data":"AA==","mime_type":"image/png"})).unwrap();
    assert_eq!(
        to_value(content).unwrap(),
        json!({"type":"image","data":"AA==","mimeType":"image/png"})
    );
    let duplicate = json!({"type":"image","data":"x","mimeType":"a","mime_type":"b"});
    assert!(from_value::<ToolContent>(duplicate).is_err());
    assert!(from_value::<ToolContent>(json!({"type":"unknown"})).is_err());
    assert!(from_value::<ToolContent>(json!({"type":"image","data":"x"})).is_err());
}
