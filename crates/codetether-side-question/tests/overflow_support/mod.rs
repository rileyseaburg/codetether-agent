use codetether_provider_core::*;
use std::sync::{Arc, Mutex};
pub const OVERFLOW: &str = "codex-permanent: Your input exceeds the context window of this model";
pub struct Backend {
    pub requests: Mutex<Vec<CompletionRequest>>,
    pub failures: usize,
    pub error: &'static str,
}
impl Backend {
    pub fn new(failures: usize, error: &'static str) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            failures,
            error,
        })
    }
}
impl codetether_side_question::Registry for Backend {
    fn resolve(registry: &Arc<Self>, _: &str) -> Option<(Arc<dyn Provider>, String)> {
        Some((registry.clone(), "gpt-6-astra".into()))
    }
}
#[async_trait::async_trait]
impl Provider for Backend {
    fn name(&self) -> &str {
        "overflow-test"
    }
    async fn list_models(&self) -> anyhow::Result<Vec<ModelInfo>> {
        Ok(vec![])
    }
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionResponse> {
        let mut requests = self.requests.lock().unwrap();
        requests.push(request);
        if requests.len() <= self.failures {
            return Err(anyhow::anyhow!(self.error).context("provider request failed"));
        }
        Ok(CompletionResponse {
            message: Message {
                role: Role::Assistant,
                content: vec![ContentPart::Text {
                    text: "answer".into(),
                }],
            },
            usage: Usage::default(),
            finish_reason: FinishReason::Stop,
        })
    }
    async fn complete_stream(
        &self,
        _: CompletionRequest,
    ) -> anyhow::Result<futures::stream::BoxStream<'static, StreamChunk>> {
        unreachable!()
    }
}
pub fn history() -> Vec<Message> {
    vec![
        Message {
            role: Role::Tool,
            content: vec![
                ContentPart::ToolResult {
                    tool_call_id: "old".into(),
                    content: "🦀 history ".repeat(1000)
                },
                ContentPart::Thinking {
                    text: "hidden".into(),
                    signature: Some("opaque".repeat(1000))
                },
                ContentPart::Image {
                    url: "data:image/png;base64,omitted".into(),
                    mime_type: None
                },
            ]
        };
        1000
    ]
}
