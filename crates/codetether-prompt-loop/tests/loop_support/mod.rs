mod completion;
mod goal;
mod lifecycle;
mod requests;
mod usage;
use codetether_prompt_loop::LoopState;
pub struct State {
    pub progress: LoopState,
    pub fail_accounting: bool,
    pub terminal: bool,
    pub sent: usize,
    pub handled: usize,
    pub recovered: usize,
    pub continued: usize,
    pub accounted_tokens: usize,
    pub status: Option<codetether_goal_core::GoalStatus>,
}
impl State {
    pub fn new() -> Self {
        Self {
            progress: LoopState::new(Some(1)),
            fail_accounting: false,
            terminal: true,
            sent: 0,
            handled: 0,
            recovered: 0,
            continued: 0,
            accounted_tokens: 0,
            status: None,
        }
    }
}
