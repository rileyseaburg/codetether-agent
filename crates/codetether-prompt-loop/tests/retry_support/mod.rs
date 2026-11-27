mod new;
use codetether_context_policy::{derivation::DerivePolicy, projection::helpers::DerivedContext};
use codetether_prompt_loop::completion::{Attempt, Host};
use codetether_provider_core::Message;
use codetether_session_events::SessionEvent;
use tokio::sync::mpsc;
pub struct RetryHost {
    pub attempt: Attempt,
    pub failures: usize,
}
impl Host for RetryHost {
    type Snapshot = ();
    fn attempt(&mut self) -> &mut Attempt {
        &mut self.attempt
    }
    async fn derive(
        &mut self,
        _: DerivePolicy,
        _: Option<usize>,
    ) -> anyhow::Result<DerivedContext> {
        panic!("retry delay must not compact context")
    }
    fn failed(&mut self) {
        self.failures += 1;
    }
    fn failover(&mut self) -> anyhow::Result<bool> {
        Ok(false)
    }
    async fn proactive(&mut self, _: usize) -> Option<Message> {
        None
    }
    fn events(&self) -> Option<&mpsc::Sender<SessionEvent<()>>> {
        None
    }
}
