//! Migrated application provider regression.
use super::*;
#[test]
fn normal_zai_requests_enable_preserved_thinking() {
    let request = CompletionRequest {
        messages: vec![Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "Explain the tradeoffs.".to_string(),
            }],
        }],
        tools: vec![],
        model: "glm-5.1".to_string(),
        temperature: None,
        top_p: None,
        max_tokens: Some(1024),
        stop: vec![],
    };

    assert!(!should_disable_thinking_for_request(&request));
    assert_eq!(thinking_config_for_request(&request)["type"], "enabled");
    assert_eq!(
        thinking_config_for_request(&request)["clear_thinking"],
        false
    );
}

#[test]
fn forced_thinking_models_never_disable_thinking() {
    for model in ["glm-5.4", "zai/glm-5.4", "glm-5.3", "glm-5.3-flash"] {
        let request = CompletionRequest {
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "Reply with exactly: ok".to_string(),
                }],
            }],
            tools: vec![],
            model: model.to_string(),
            temperature: None,
            top_p: None,
            max_tokens: Some(20),
            stop: vec![],
        };

        assert!(!should_disable_thinking_for_request(&request), "{model}");
        assert_eq!(
            thinking_config_for_request(&request),
            json!({"type": "enabled", "clear_thinking": false}),
            "{model}"
        );
    }
}
