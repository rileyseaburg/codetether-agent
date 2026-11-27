use super::State;
use codetether_prompt_loop::completion::{Attempt, driver::Requests};
use codetether_provider_core::{
    CompletionRequest, CompletionResponse, FinishReason, Message, Role, Usage,
};
impl Requests for State {
    async fn initialize(&mut self, _: usize) -> anyhow::Result<Attempt> {
        Ok(crate::retry_support::RetryHost::new().attempt)
    }
    async fn build(&mut self, _: &mut Attempt) -> anyhow::Result<CompletionRequest> {
        Ok(CompletionRequest {
            messages: vec![],
            tools: vec![],
            model: "test".into(),
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: vec![],
        })
    }
    async fn dispatch(&mut self, _: CompletionRequest) -> anyhow::Result<CompletionResponse> {
        self.sent += 1;
        Ok(CompletionResponse {
            message: Message {
                role: Role::Assistant,
                content: vec![],
            },
            usage: Usage {
                prompt_tokens: 10,
                completion_tokens: 5,
                ..Usage::default()
            },
            finish_reason: FinishReason::Stop,
        })
    }
}
