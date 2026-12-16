use super::*;

fn message(role: Role, text: &str) -> Message {
    Message {
        role,
        content: vec![ContentPart::Text { text: text.into() }],
    }
}

#[test]
fn only_standalone_greetings_default_to_no_thinking() {
    let hello = message(Role::User, "Hello!");
    assert!(greeting(&[
        message(Role::System, "assistant"),
        hello.clone()
    ]));
    assert!(!greeting(&[message(Role::User, "Hello! fix my project")]));
    assert!(!greeting(&[message(Role::Assistant, "prior"), hello]));
    assert!(!greeting(&[]));
}

#[test]
fn explicit_options_win_and_tool_requests_keep_the_server_default() {
    let mut request = CompletionRequest {
        messages: vec![message(Role::User, "hi")],
        tools: vec![],
        model: "qwen4-35b".into(),
        temperature: None,
        top_p: None,
        max_tokens: None,
        stop: vec!["END".into()],
    };
    for (setting, expected) in [(None, false), (Some(true), true), (Some(false), false)] {
        let mut body = json!({});
        configure(&mut body, &request, setting);
        assert_eq!(body["chat_template_kwargs"]["enable_thinking"], expected);
        assert_eq!(body["return_progress"], true);
        assert_eq!(body["cache_prompt"], true);
        assert_eq!(body["stop"][0], "END");
    }
    request
        .tools
        .push(codetether_provider_core::ToolDefinition {
            name: "read".into(),
            description: String::new(),
            parameters: json!({}),
        });
    let mut body = json!({});
    configure(&mut body, &request, None);
    assert!(body.get("chat_template_kwargs").is_none());
}
