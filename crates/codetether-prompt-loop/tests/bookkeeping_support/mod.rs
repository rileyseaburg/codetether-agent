use codetether_prompt_loop::{
    Call, LoopState,
    tool_driver::{Effects, Execute, Policy},
};
use codetether_tool_outcome::Outcome;
pub struct State {
    pub progress: LoopState,
    pub ledger: codetether_repeat_guard::ProgressLedger,
    pub executed: usize,
    pub rejected: usize,
}
impl State {
    pub fn new() -> Self {
        Self {
            progress: LoopState::new(None),
            ledger: Default::default(),
            executed: 0,
            rejected: 0,
        }
    }
}
impl Policy for State {
    fn blocked(&mut self, call: &Call) -> Option<String> {
        self.ledger.blocked_edit(&call.name, &call.input)
    }
    fn progress(&mut self) -> &mut LoopState {
        &mut self.progress
    }
    fn codesearch_guard(&mut self, _: usize) -> bool {
        false
    }
}
impl Execute for State {
    async fn execute(&mut self, call: &Call) -> anyhow::Result<Outcome> {
        self.executed += 1;
        Ok(Outcome {
            rendered: if call.name == "get_goal" {
                "null"
            } else {
                "tasks"
            }
            .into(),
            success: true,
            metadata: None,
            duration_ms: 0,
            codesearch_miss: false,
            approval_feedback: None,
        })
    }
}
impl Effects for State {
    async fn start(&mut self, _: &Call) {}
    async fn discover(&mut self, _: &Call) -> anyhow::Result<bool> {
        panic!("not discovery")
    }
    fn request(&mut self, step: usize, call: &Call) {
        self.ledger.observe_message(
            &codetether_provider_core::Message {
                role: codetether_provider_core::Role::Assistant,
                content: vec![codetether_provider_core::ContentPart::ToolCall {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    arguments: call.input.to_string(),
                    thought_signature: None,
                }],
            },
            step * 2,
        );
    }
    async fn rejected(&mut self, call: &Call, content: String) {
        self.rejected += 1;
        self.ledger.observe_outcome(&call.id, &content, false, 100);
    }
    async fn refresh(&mut self, _: &Call, _: bool) -> anyhow::Result<()> {
        Ok(())
    }
    async fn publish(&mut self, step: usize, call: &Call, outcome: Outcome) -> anyhow::Result<()> {
        self.ledger
            .observe_outcome(&call.id, &outcome.rendered, outcome.success, step * 2 + 1);
        Ok(())
    }
}
