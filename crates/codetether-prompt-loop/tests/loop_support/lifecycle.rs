use super::State;
use codetether_prompt_loop::{StepFlow, lifecycle::Effects};
use codetether_provider_core::CompletionResponse;
use codetether_session_events::SessionResult;
impl Effects for State {
    async fn begin(&mut self, _: usize) -> anyhow::Result<()> {
        Ok(())
    }
    async fn normalize(&mut self, response: CompletionResponse) -> CompletionResponse {
        response
    }
    async fn handle(&mut self, _: usize, _: CompletionResponse) -> anyhow::Result<StepFlow> {
        self.handled += 1;
        Ok(if self.terminal {
            StepFlow::Finish
        } else {
            StepFlow::Continue
        })
    }
    async fn finish(&mut self) -> anyhow::Result<SessionResult> {
        Ok(SessionResult {
            text: "test".into(),
            session_id: "test".into(),
            budget_exhausted: false,
        })
    }
}
