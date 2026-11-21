//! Verify `HumanRelayProvider` completion, `<tool_call>` recovery, and streaming.

use crate::tui::human_relay::{HumanRelayProvider, RelayAction, runtime, view};
use codetether_provider_core::{
    CompletionRequest, ContentPart, FinishReason, Message, Provider, Role, StreamChunk,
    ToolDefinition,
};
use futures::StreamExt as _;
use serde_json::json;

#[tokio::test]
async fn provider_recovers_tool_calls_from_pasted_web_ai_response() {
    let provider = HumanRelayProvider::new();
    assert!(provider.list_models().await.unwrap().len() >= 3);
    let req = CompletionRequest {
        messages: vec![Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "Read Cargo.toml".into(),
            }],
        }],
        tools: vec![ToolDefinition {
            name: "read".into(),
            description: "Read file".into(),
            parameters: json!({"type": "object"}),
        }],
        model: "human-relay".into(),
        temperature: None,
        top_p: None,
        max_tokens: None,
        stop: vec![],
    };
    let task = tokio::spawn(runtime::scope("hr-prov".into(), async move {
        provider.complete_stream(req).await
    }));
    while runtime::pending("hr-prov").is_none() {
        tokio::task::yield_now().await;
    }
    view::paste(
        Some("hr-prov"),
        "Let me read that.\n<tool_call>\n{\"name\":\"read\",\"arguments\":{\"path\":\"Cargo.toml\"}}\n</tool_call>",
    );
    runtime::act("hr-prov", RelayAction::Submit);
    let chunks: Vec<StreamChunk> = task.await.unwrap().unwrap().collect().await;
    assert!(
        chunks
            .iter()
            .any(|c| matches!(c, StreamChunk::ToolCallStart { name, .. } if name == "read"))
    );
    let _ = FinishReason::ToolCalls;
}
