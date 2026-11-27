use super::State;
use codetether_prompt_loop::{
    LoopState,
    completion::{Attempt, driver::Effects},
};
use codetether_provider_core::CompletionResponse;
use std::time::Duration;
impl Effects for State {
    fn succeeded(&mut self, _: codetether_context_policy::relevance::Bucket) {}
    async fn usage(
        &mut self,
        response: &CompletionResponse,
        elapsed: Duration,
    ) -> anyhow::Result<()> {
        codetether_prompt_loop::usage::record(self, response, elapsed).await
    }
    fn progress(&mut self) -> &mut LoopState {
        &mut self.progress
    }
    async fn checkpoint(&mut self, _: &anyhow::Error) -> anyhow::Result<()> {
        Ok(())
    }
    async fn recover(
        &mut self,
        _: usize,
        _: &mut Attempt,
        _: &anyhow::Error,
    ) -> anyhow::Result<bool> {
        self.recovered += 1;
        Ok(false)
    }
}
