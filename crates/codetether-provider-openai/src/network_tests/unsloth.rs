//! Unsloth Studio discovery, URL normalization, streaming, and completion tests.
use super::*;

#[tokio::test]
async fn unsloth_discovery_prioritizes_loaded_models_and_normalizes_root_url() {
    let payload = json!({"data":[
        {"id":"cached/model-a","loaded":false,"context_length":32768},
        {"id":"unsloth/qwen3-32b","loaded":true,"max_model_len":131072,"max_completion_tokens":8192},
        {"id":"cached/model-b","loaded":false},
        {"id":"unsloth/gemma-4-26b","loaded":true,"context_window":65536}
    ]})
    .to_string();
    let (url, server) = serve(vec![reply(200, "application/json", payload)]);
    let root_url = url.trim_end_matches("/v1").to_string();
    let provider =
        OpenAIProvider::with_base_url("fixture-key".into(), root_url, "unsloth").unwrap();
    let models = provider.list_models().await.unwrap();
    let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "unsloth/qwen3-32b",
            "unsloth/gemma-4-26b",
            "cached/model-a",
            "cached/model-b",
        ]
    );
    assert_eq!(models[0].provider, "unsloth");
    assert_eq!(models[0].context_window, 131_072);
    assert_eq!(models[0].max_output_tokens, Some(8_192));
    assert_eq!(models[1].context_window, 65_536);
    assert_eq!(models[2].context_window, 32_768);
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/models");
    assert!(
        calls[0]
            .headers
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-key")
    );
}

#[tokio::test]
async fn unsloth_stream_uses_reasoning_sse_and_strips_leaf_endpoint_url() {
    let payload = format!(
        "{}{}{}{}{}",
        frame(json!({"reasoning_content":"step 1"})),
        "data:{\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n",
        frame(
            json!({"tool_calls":[{"index":0,"id":"call-1","function":{"name":"read","arguments":"{\"path\":"}}]})
        ),
        frame(json!({"tool_calls":[{"index":0,"function":{"arguments":"\"Cargo.toml\"}"}}]})),
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":4,\"completion_tokens\":6,\"total_tokens\":10}}\n\ndata: [DONE]\n\n"
    );
    let (url, server) = serve(vec![reply(200, "text/event-stream", payload)]);
    let leaf_url = format!("{url}/chat/completions");
    let provider =
        OpenAIProvider::with_base_url("fixture-key".into(), leaf_url, "unsloth").unwrap();
    let mut input = request("unsloth/qwen3-32b");
    input.stop = vec!["STOP".into()];
    input.tools.push(ToolDefinition {
        name: "read".into(),
        description: "fixture".into(),
        parameters: json!({"type":"object"}),
    });
    let chunks: Vec<_> = provider
        .complete_stream(input)
        .await
        .unwrap()
        .collect()
        .await;
    assert!(matches!(&chunks[0], StreamChunk::Thinking(text) if text == "step 1"));
    assert!(matches!(&chunks[1], StreamChunk::Text(text) if text == "hello"));
    assert!(
        chunks
            .iter()
            .any(|chunk| matches!(chunk, StreamChunk::ToolCallStart { id, name } if id == "call-1" && name == "read"))
    );
    assert!(
        matches!(chunks.last(), Some(StreamChunk::Done { usage: Some(usage) }) if usage.total_tokens == 10)
    );
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/chat/completions");
    assert!(
        calls[0]
            .headers
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-key")
    );
    assert_eq!(calls[0].body["model"], "unsloth/qwen3-32b");
    assert_eq!(calls[0].body["max_completion_tokens"], 9);
    assert_eq!(calls[0].body["stop"], json!(["STOP"]));
    assert_eq!(calls[0].body["stream"], true);
    assert!(calls[0].body.get("max_tokens").is_none());
}

#[tokio::test]
async fn unsloth_completion_sends_max_completion_tokens_and_stop() {
    let (url, server) = serve(vec![reply(200, "application/json", chat())]);
    let health_url = format!("{}/api/health", url.trim_end_matches("/v1"));
    let provider =
        OpenAIProvider::with_base_url("fixture-key".into(), health_url, "unsloth").unwrap();
    let mut input = request("default");
    input.stop = vec!["DONE".into()];
    let response = provider.complete(input).await.unwrap();
    assert_eq!(response.message.role, Role::Assistant);
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/chat/completions");
    assert_eq!(calls[0].body["model"], "default");
    assert_eq!(calls[0].body["max_completion_tokens"], 9);
    assert_eq!(calls[0].body["stop"], json!(["DONE"]));
    assert!(calls[0].body.get("max_tokens").is_none());
}

#[tokio::test]
async fn unsloth_resolves_bare_model_suffix_via_models_catalog() {
    let models_payload = json!({"data":[
        {"id":"cached/Qwen4-35B-A3B-GGUF","loaded":false},
        {"id":"unsloth/Qwen4-35B-A3B-GGUF","loaded":true}
    ]})
    .to_string();
    let stream_payload = format!("{}data: [DONE]\n\n", frame(json!({"content":"ok"})));
    let (url, server) = serve(vec![
        reply(200, "application/json", models_payload),
        reply(200, "text/event-stream", stream_payload),
    ]);
    let provider = OpenAIProvider::with_base_url("fixture-key".into(), url, "unsloth").unwrap();
    let chunks: Vec<_> = provider
        .complete_stream(request("Qwen4-35B-A3B-GGUF"))
        .await
        .unwrap()
        .collect()
        .await;
    assert!(
        chunks
            .iter()
            .any(|c| matches!(c, StreamChunk::Text(t) if t == "ok"))
    );
    let calls = server.join().unwrap();
    assert_eq!(calls[0].path, "/v1/models");
    assert_eq!(calls[1].path, "/v1/chat/completions");
    assert_eq!(calls[1].body["model"], "unsloth/Qwen4-35B-A3B-GGUF");
}
