use codetether_provider_core::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Default)]
pub struct Backend(pub AtomicUsize);
impl codetether_side_question::Registry for Backend {
    fn resolve(registry: &Arc<Self>, _: &str) -> Option<(Arc<dyn Provider>, String)> {
        Some((registry.clone(), "gpt-6-astra".into()))
    }
}
#[async_trait::async_trait]
impl Provider for Backend {
    fn name(&self) -> &str {
        "bounded-ask-test"
    }
    async fn list_models(&self) -> anyhow::Result<Vec<ModelInfo>> {
        Ok(vec![])
    }
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionResponse> {
        self.0.fetch_add(1, Ordering::SeqCst);
        assert!(request.tools.is_empty());
        assert_eq!(request.max_tokens, Some(1024));
        assert!(serde_json::to_string(&request.messages)?.len() < 27_000);
        let Some(ContentPart::Text { text }) =
            request.messages.last().and_then(|m| m.content.first())
        else {
            panic!("missing question");
        };
        assert!(text.ends_with("Explain the Terraform change exactly."));
        assert!(text.contains("cannot resume goal execution"));
        Ok(CompletionResponse {
            message: Message {
                role: Role::Assistant,
                content: vec![ContentPart::Text {
                    text: "The explanation is ready.".into(),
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
#[derive(Default)]
pub struct View {
    pub status: String,
    pub answers: Vec<String>,
}
impl codetether_side_question::View for View {
    fn set_status(&mut self, status: String) {
        self.status = status;
    }
    fn push_system_message(&mut self, message: String) {
        self.answers.push(message);
    }
    fn scroll_to_bottom(&mut self) {}
}
