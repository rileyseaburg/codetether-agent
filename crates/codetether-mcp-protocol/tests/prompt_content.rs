use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn prompt_messages_preserve_roles_tags_and_snake_case_images() {
    for wire in [
        json!({"role":"user","content":{"type":"text","text":"hi"}}),
        json!({"role":"assistant","content":{"type":"image","data":"AA==","mime_type":"image/png"}}),
        json!({"role":"user","content":{"type":"resource","resource":{"uri":"x","blob":"AA=="}}}),
    ] {
        let message: PromptMessage = from_value(wire.clone()).unwrap();
        assert_eq!(to_value(message).unwrap(), wire);
    }
    assert!(
        from_value::<PromptContent>(json!({"type":"image","data":"x","mimeType":"a"})).is_err()
    );
    assert!(from_value::<PromptRole>(json!("system")).is_err());
}

#[test]
fn prompt_role_keeps_copy_trait_and_lowercase_names() {
    let role = PromptRole::User;
    let copied = role;
    assert!(matches!(copied, PromptRole::User));
    assert_eq!(to_value(PromptRole::Assistant).unwrap(), json!("assistant"));
    assert_eq!(to_value(role).unwrap(), json!("user"));
}
