use super::State;
use codetether_goal_core::GoalStatus;
use codetether_prompt_loop::{LoopState, StepFlow, goal_recovery::Host};
use codetether_session_events::SessionEvent;
use tokio::sync::mpsc;
impl Host for State {
    type Snapshot = ();
    fn progress(&mut self) -> &mut LoopState {
        &mut self.progress
    }
    async fn active(&mut self) -> bool {
        true
    }
    fn events(&self) -> Option<&mpsc::Sender<SessionEvent<()>>> {
        None
    }
    async fn set_status(&mut self, status: GoalStatus) -> anyhow::Result<bool> {
        self.status = Some(status);
        Ok(true)
    }
    async fn continue_goal(&mut self) -> anyhow::Result<StepFlow> {
        self.continued += 1;
        Ok(if self.terminal {
            StepFlow::ContinueGoal
        } else {
            StepFlow::Finish
        })
    }
}
