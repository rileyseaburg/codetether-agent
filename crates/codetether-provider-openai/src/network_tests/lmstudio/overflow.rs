//! Oversized prompts are rejected locally, including hidden/system/tool bytes.
use super::*;

#[tokio::test]
async fn lmstudio_refuses_system_tools_results_and_unicode_before_chat() {
    for source in ["system", "developer", "tools", "result", "unicode"] {
        let (url, server) = serve(vec![metadata(4608)]);
        let mut input = request(MODEL);
        match source {
            "tools" => input.tools.push(ToolDefinition {
                name: "lookup".into(),
                description: "x".repeat(5000),
                parameters: json!({"type":"object"}),
            }),
            "result" => input.messages.push(Message {
                role: Role::Tool,
                content: vec![ContentPart::ToolResult {
                    tool_call_id: "call".into(),
                    content: "x".repeat(5000),
                }],
            }),
            "system" | "developer" => input.messages.insert(
                0,
                Message {
                    role: if source == "system" {
                        Role::System
                    } else {
                        Role::Developer
                    },
                    content: vec![ContentPart::Text {
                        text: "x".repeat(5000),
                    }],
                },
            ),
            "unicode" => {
                input.messages[0].content = vec![ContentPart::Text {
                    text: "界".repeat(1600),
                }]
            }
            _ => unreachable!(),
        }
        let error = match provider(url).complete_stream(input).await {
            Ok(_) => panic!("oversized {source} was sent"),
            Err(error) => error,
        };
        assert!(
            error.to_string().contains("context budget exceeded"),
            "{source}: {error}"
        );
        let calls = server.join().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].path, "/api/v0/models");
    }
}

#[tokio::test]
async fn lmstudio_refuses_unsized_media_instead_of_guessing_url_token_cost() {
    let (url, server) = serve(vec![metadata(4608)]);
    let mut input = request(MODEL);
    input.messages[0].content.push(ContentPart::Image {
        url: "https://example.invalid/image.png".into(),
        mime_type: None,
    });
    let error = provider(url).complete(input).await.unwrap_err();
    assert!(
        error
            .to_string()
            .contains("cannot safely size image/file inputs")
    );
    assert_eq!(server.join().unwrap().len(), 1);
}

#[tokio::test]
async fn lmstudio_small_explicit_output_limit_is_preserved() {
    let (url, server) = serve(vec![metadata(4608), reply(200, "application/json", chat())]);
    provider(url).complete(request(MODEL)).await.unwrap();
    let calls = server.join().unwrap();
    assert_eq!(calls[1].body["max_tokens"], 9);
}
