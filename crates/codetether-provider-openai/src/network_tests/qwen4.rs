//! Local Qwen4 (`llama-server`) discovery, URL normalization, streaming, and completion tests.
use super::*;

#[tokio::test]
async fn qwen4_discovery_reads_llama_cpp_meta_n_ctx_and_allows_no_api_key() {
    let payload = json!({
        "object": "list",
        "data": [{
            "id": "qwen4-35b",
            "object": "model",
            "owned_by": "llamacpp",
            "meta": {
                "n_ctx": 32768,
                "n_ctx_train": 1048576,
                "ftype": "Q4_K - Medium"
            }
        }]
    })
    .to_string();
    let (url, server) = serve(vec![reply(200, "application/json", payload)]);
    let root_url = url.trim_end_matches("/v1").to_string();
    let provider =
        OpenAIProvider::with_base_url_optional_key(None, root_url, "qwen4").unwrap();
    let models = provider.list_models().await.unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].id, "qwen4-35b");
    assert_eq!(models[0].provider, "qwen4");
    assert_eq!(models[0].context_window, 32_768);
    assert!(models[0].supports_tools);
    assert!(models[0].supports_streaming);
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/models");
    assert!(!calls[0].headers.to_ascii_lowercase().contains("authorization:"));
}

#[tokio::test]
async fn qwen4_stream_uses_reasoning_sse_and_preserves_tool_calls() {
    let payload = format!(
        "{}{}{}{}{}",
        frame(json!({"reasoning_content": "checking files"})),
        "data: {\"choices\":[{\"delta\":{\"content\":\"done\"}}]}\n\n",
        frame(
            json!({"tool_calls":[{"index":0,"id":"call-q4","function":{"name":"read","arguments":"{\"path\":"}}]})
        ),
        frame(json!({"tool_calls":[{"index":0,"function":{"arguments":"\"Cargo.toml\"}"}}]})),
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":29,\"completion_tokens\":60,\"total_tokens\":89}}\n\ndata: [DONE]\n\n"
    );
    let (url, server) = serve(vec![reply(200, "text/event-stream", payload)]);
    let health_url = format!("{}/health", url.trim_end_matches("/v1"));
    let provider =
        OpenAIProvider::with_base_url_optional_key(None, health_url, "qwen4").unwrap();
    let mut input = request("qwen4-35b");
    input.stop = vec!["STOP".into()];
    input.tools.push(ToolDefinition {
        name: "read".into(),
        description: "fixture".into(),
        parameters: json!({"type": "object"}),
    });
    let chunks: Vec<_> = provider
        .complete_stream(input)
        .await
        .unwrap()
        .collect()
        .await;
    assert!(matches!(&chunks[0], StreamChunk::Thinking(text) if text == "checking files"));
    assert!(matches!(&chunks[1], StreamChunk::Text(text) if text == "done"));
    assert!(chunks.iter().any(|chunk| {
        matches!(chunk, StreamChunk::ToolCallStart { id, name } if id == "call-q4" && name == "read")
    }));
    assert!(matches!(
        chunks.last(),
        Some(StreamChunk::Done { usage: Some(usage) }) if usage.total_tokens == 89
    ));
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/chat/completions");
    assert_eq!(calls[0].body["model"], "qwen4-35b");
    assert_eq!(calls[0].body["max_completion_tokens"], 9);
    assert_eq!(calls[0].body["stop"], json!(["STOP"]));
    assert_eq!(calls[0].body["stream"], true);
}

#[tokio::test]
async fn qwen4_resolves_default_alias_from_models_endpoint() {
    let models_payload = json!({
        "data": [{"id": "qwen4-35b", "meta": {"n_ctx": 32768}}]
    })
    .to_string();
    let stream_payload = format!("{}data: [DONE]\n\n", frame(json!({"content": "ok"})));
    let (url, server) = serve(vec![
        reply(200, "application/json", models_payload),
        reply(200, "text/event-stream", stream_payload),
    ]);
    let provider = OpenAIProvider::with_base_url_optional_key(None, url, "qwen4").unwrap();
    let chunks: Vec<_> = provider
        .complete_stream(request("default"))
        .await
        .unwrap()
        .collect()
        .await;
    assert!(
        chunks
            .iter()
            .any(|chunk| matches!(chunk, StreamChunk::Text(text) if text == "ok"))
    );
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/models");
    assert_eq!(calls[1].path, "/v1/chat/completions");
    assert_eq!(calls[1].body["model"], "qwen4-35b");
}
