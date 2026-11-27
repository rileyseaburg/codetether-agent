use super::State;
use codetether_prompt_loop::{LoopState, usage::Host};
use codetether_session_events::SessionEvent;
use std::time::Duration;
use tokio::sync::mpsc;
impl Host for State {
    type Snapshot = ();
    fn target(&self) -> (&str, &str) {
        ("test", "test")
    }
    fn progress(&mut self) -> &mut LoopState {
        &mut self.progress
    }
    async fn account(&mut self, tokens: usize, _: Duration) -> anyhow::Result<()> {
        self.accounted_tokens = tokens;
        anyhow::ensure!(!self.fail_accounting, "journal service unavailable");
        Ok(())
    }
    fn events(&self) -> Option<&mpsc::Sender<SessionEvent<()>>> {
        None
    }
}
