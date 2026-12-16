//! Opt-in live checks using only synthetic messages and the DeepSeek Vault entry.
//! Run with `cargo test -p codetether-provider-deepseek --test live -- --ignored`.
use anyhow::{Result, ensure};
use codetether_provider_core::{
    CompletionRequest, ContentPart, FinishReason, Message, Provider, Role, StreamChunk,
    ToolDefinition,
};
use codetether_provider_deepseek::DeepSeekProvider;
use futures::StreamExt;
use serde_json::json;
use std::process::Command;

fn provider() -> Result<DeepSeekProvider> {
    let output = Command::new("vault")
        .args([
            "kv",
            "get",
            "-field=api_key",
            "secret/codetether/providers/deepseek",
        ])
        .output()?;
    ensure!(
        output.status.success(),
        "Vault could not read the DeepSeek key"
    );
    let key = std::str::from_utf8(&output.stdout)?.trim();
    ensure!(!key.is_empty(), "Empty DeepSeek key");
    DeepSeekProvider::with_base_url(key.into(), "https://api.deepseek.com/v1".into())
}

fn request(model: &str) -> CompletionRequest {
    CompletionRequest {
        model: model.into(),
        messages: vec![Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "Call read_value once for key x. Then answer with only the returned number."
                    .into(),
            }],
        }],
        tools: vec![ToolDefinition {
            name: "read_value".into(),
            description: "Look up a test value".into(),
            parameters: json!({"type":"object","properties":{"key":{"type":"string"}},"required":["key"]}),
        }],
        max_tokens: Some(256),
        temperature: None,
        top_p: None,
        stop: vec![],
    }
}

async fn round_trip(model: &str) -> Result<()> {
    let provider = provider()?;
    assert!(provider.supports_structured_streaming());
    let mut req = request(model);
    let response = provider.complete(req.clone()).await?;
    assert_eq!(response.finish_reason, FinishReason::ToolCalls);
    assert!(response.usage.total_tokens > 0);
    let id = response
        .message
        .content
        .iter()
        .find_map(|part| match part {
            ContentPart::ToolCall {
                id,
                name,
                arguments,
                ..
            } if name == "read_value" => {
                assert_eq!(
                    serde_json::from_str::<serde_json::Value>(arguments).unwrap()["key"],
                    "x"
                );
                Some(id.clone())
            }
            _ => None,
        })
        .expect("expected read_value");
    req.messages.push(response.message);
    req.messages.push(Message {
        role: Role::Tool,
        content: vec![ContentPart::ToolResult {
            tool_call_id: id,
            content: "17".into(),
        }],
    });
    let mut stream = provider.complete_stream(req.clone()).await?;
    let mut answer = String::new();
    let mut stopped = false;
    let mut done = false;
    while let Some(event) = stream.next().await {
        match event {
            StreamChunk::Text(text) => answer.push_str(&text),
            StreamChunk::FinishReason(reason) => stopped = reason == FinishReason::Stop,
            StreamChunk::Done { usage } => done = usage.is_some_and(|u| u.total_tokens > 0),
            StreamChunk::Error(error) => anyhow::bail!("{error}"),
            _ => {}
        }
    }
    assert!(stopped && done && answer.trim() == "17");
    // Resume after the same call lost its result and reasoning during compaction.
    req.messages.pop();
    req.messages[1]
        .content
        .retain(|part| !matches!(part, ContentPart::Thinking { .. }));
    req.messages.push(Message {
        role: Role::User,
        content: vec![ContentPart::Text {
            text: "Cancel the lookup. Reply only OK.".into(),
        }],
    });
    let resumed = provider.complete(req).await?;
    assert!(resumed.usage.total_tokens > 0);
    Ok(())
}

#[tokio::test]
#[ignore = "uses the Vault CLI and billable DeepSeek completions"]
async fn deepseek_pro_stream() -> Result<()> {
    round_trip("deepseek-v4-pro").await
}

#[tokio::test]
#[ignore = "uses the Vault CLI and billable DeepSeek completions"]
async fn deepseek_flash_stream() -> Result<()> {
    round_trip("deepseek-v4-flash").await
}
