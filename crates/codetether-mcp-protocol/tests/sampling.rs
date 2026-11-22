use codetether_mcp_protocol::*;
use serde_json::{from_value, json, to_value};

#[test]
fn sampling_options_are_omitted_and_numeric_ranges_are_not_validated() {
    let request: CreateMessageParams = from_value(json!({"messages":[]})).unwrap();
    assert!(request.model_preferences.is_none() && request.system_prompt.is_none());
    assert_eq!(to_value(request).unwrap(), json!({"messages":[]}));
    let wire = json!({"messages":[],"modelPreferences":{"hints":[{}, {"name":"model"}],"costPriority":-1.0,"speedPriority":2.0,"intelligencePriority":0.5},"systemPrompt":"system","maxTokens":-1});
    let request: CreateMessageParams = from_value(wire.clone()).unwrap();
    assert_eq!(request.max_tokens, Some(-1));
    assert_eq!(to_value(request).unwrap(), wire);
    let preferences: ModelPreferences = from_value(json!({})).unwrap();
    assert_eq!(to_value(preferences).unwrap(), json!({}));
    assert!(
        from_value::<CreateMessageParams>(json!({"messages":[],"maxTokens":2147483648_i64}))
            .is_err()
    );
}

#[test]
fn sampling_messages_and_replies_preserve_image_keys_and_roles() {
    let wire =
        json!({"role":"user","content":{"type":"image","data":"AA==","mime_type":"image/png"}});
    let message: SamplingMessage = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(message).unwrap(), wire);
    let wire = json!({"role":"assistant","content":{"type":"text","text":"hi"},"model":"m"});
    let reply: CreateMessageResult = from_value(wire.clone()).unwrap();
    assert!(reply.stop_reason.is_none());
    assert_eq!(to_value(reply).unwrap(), wire);
    let wire = json!({"role":"assistant","content":{"type":"text","text":"hi"},"model":"m","stopReason":"endTurn"});
    let reply: CreateMessageResult = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(reply).unwrap(), wire);
    assert!(
        from_value::<SamplingContent>(json!({"type":"image","data":"x","mimeType":"a"})).is_err()
    );
    assert!(from_value::<SamplingContent>(json!({"type":"resource","resource":{}})).is_err());
}
