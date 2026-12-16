//! Measure Qwen4's first request after session, tool and routing policy.
use super::*;
use codetether_request_tokens::estimate_request_tokens;

fn input() -> String {
    "Explain this Rust example in detail.".repeat(160)
}

fn check_request(i: usize, request: CompletionRequest) -> Vec<StreamChunk> {
    assert_eq!(i, 0);
    let [identity, rules, user] = request.messages.as_slice() else {
        panic!("expected routing identity, system instructions and user input");
    };
    let estimate = estimate_request_tokens("", &request.messages[..2], &request.tools);
    assert!(estimate < 1000, "estimated {estimate} startup tokens");
    let identity = text(identity, Role::System);
    let rules = text(rules, Role::System);
    assert!(identity.contains("qwen4-35b"));
    assert!(rules.contains("AGENTS.md"));
    assert!(identity.len() + rules.len() < 1000);
    assert_eq!(text(user, Role::User), input());
    for name in ["read", "list", "apply_patch", "exec_command", "list_tools"] {
        assert!(request.tools.iter().any(|tool| tool.name == name));
    }
    vec![Text("Done.".into())]
}

fn text(message: &Message, role: Role) -> &str {
    assert_eq!(message.role, role);
    match message.content.as_slice() {
        [ContentPart::Text { text }] => text,
        _ => panic!("expected plain text"),
    }
}

#[tokio::test]
async fn qwen4_startup_prompt_includes_tools_under_1000_tokens() -> anyhow::Result<()> {
    let mut registry = ProviderRegistry::new();
    let provider = provider::Script("qwen4", Default::default(), check_request);
    registry.register(Arc::new(provider));
    let dir = tempfile::tempdir()?;
    std::fs::write(dir.path().join("AGENTS.md"), "rule\n".repeat(8000))?;
    let mut session = Session::new().await?;
    session.agent = "build".into();
    session.title = Some("Qwen4 test".into());
    session.metadata.model = Some("qwen4/qwen4-35b".into());
    session.metadata.directory = Some(dir.path().to_owned());
    let (tx, mut rx) = mpsc::channel(64);
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let result =
        run_prompt_with_events(&mut session, &input(), vec![], tx, Arc::new(registry)).await?;
    assert_eq!(result.text, "Done.");
    Ok(())
}
