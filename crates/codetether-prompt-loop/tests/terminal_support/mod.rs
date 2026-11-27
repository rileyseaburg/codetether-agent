use codetether_prompt_loop::{LoopState, StepFlow, terminal::Host};
use codetether_provider_core::Message;
pub struct State {
    pub pending: bool,
    pub progress: LoopState,
    pub messages: Vec<Message>,
    pub finalized: bool,
    pub validated: bool,
}
impl State {
    pub fn new() -> Self {
        Self {
            pending: true,
            progress: LoopState::new(None),
            messages: vec![],
            finalized: false,
            validated: false,
        }
    }
}
impl Host for State {
    fn append(&mut self, message: Message) {
        self.messages.push(message);
    }
    fn drain_steering(&mut self) -> usize {
        0
    }
    fn pending_commands(&self) -> Option<String> {
        self.pending
            .then(|| "Poll existing session 3 with write_stdin".into())
    }
    fn agent(&self) -> &str {
        "build"
    }
    fn progress(&mut self) -> &mut LoopState {
        &mut self.progress
    }
    async fn validate(&mut self) -> anyhow::Result<Option<String>> {
        self.validated = true;
        Ok(None)
    }
    async fn final_flow(&mut self) -> anyhow::Result<StepFlow> {
        self.finalized = true;
        Ok(StepFlow::Finish)
    }
}
