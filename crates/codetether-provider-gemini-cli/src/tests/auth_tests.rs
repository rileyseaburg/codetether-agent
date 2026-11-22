//! Mock-server tests for OAuth token refresh, loadCodeAssist, and generateContent.
use crate::{GeminiCliCredentials, GeminiCliProvider};
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Provider, Role};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_mock_server() -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let mut seen = Vec::new();
        for _ in 0..3 {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 8192];
            let n = sock.read(&mut buf).await.unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            seen.push(req.clone());
            let body = if req.starts_with("POST /token ") {
                r#"{"access_token":"fresh-tok","expires_in":3600,"token_type":"Bearer"}"#
            } else if req.starts_with("POST /v1internal:loadCodeAssist ") {
                r#"{"currentTier":{"id":"free-tier","name":"Free"},"cloudaicompanionProject":"demo-proj"}"#
            } else {
                r#"{"response":{"candidates":[{"content":{"parts":[{"text":"ok from cli"}]},"finishReason":"STOP"}],"usageMetadata":{"promptTokenCount":4,"candidatesTokenCount":3,"totalTokenCount":7}}}"#
            };
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            sock.write_all(reply.as_bytes()).await.unwrap();
        }
        seen
    });
    (format!("http://{addr}"), handle)
}

#[tokio::test]
async fn refreshes_expired_token_loads_project_and_completes() {
    let (base, handle) = spawn_mock_server().await;
    let creds = GeminiCliCredentials {
        access_token: Some("stale-tok".into()),
        refresh_token: Some("ref-tok".into()),
        expiry_date: Some(1),
        client_id: Some("fixture-client".into()),
        client_secret: Some("fixture-secret".into()),
        ..Default::default()
    };
    let provider = GeminiCliProvider::with_options(
        creds,
        None,
        base.clone(),
        "v1internal".into(),
        format!("{base}/token"),
    )
    .unwrap();
    let resp = provider
        .complete(CompletionRequest {
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "ping".into(),
                }],
            }],
            tools: vec![],
            model: "gemini-2.5-pro".into(),
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: vec![],
        })
        .await
        .unwrap();
    assert!(matches!(
        resp.message.content.first(),
        Some(ContentPart::Text { text }) if text == "ok from cli"
    ));
    let seen = handle.await.unwrap();
    assert_eq!(seen.len(), 3);
    assert!(seen[0].contains("grant_type=refresh_token"));
    assert!(seen[0].contains("client_id=fixture-client"));
    assert!(seen[0].contains("client_secret=fixture-secret"));
    assert!(
        seen[1]
            .to_ascii_lowercase()
            .contains("authorization: bearer fresh-tok")
    );
    assert!(seen[2].to_ascii_lowercase().contains("user-agent: "));
    assert!(seen[2].contains("\"project\":\"demo-proj\""));
}
