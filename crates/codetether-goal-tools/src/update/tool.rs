//! Model-facing update_goal schema and verified execution entry point.
use super::Host;
use anyhow::Result;
use async_trait::async_trait;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::{Value, json};
use std::marker::PhantomData;
/// Goal-transition request tool using an independent verifier.
/// # Examples
/// ```no_run
/// fn tool<H: codetether_goal_tools::UpdateHost>() {
///     let _tool = codetether_goal_tools::UpdateGoalTool::<H>::new();
/// }
/// ```
pub struct UpdateGoalTool<H>(PhantomData<fn() -> H>);
impl<H> UpdateGoalTool<H> {
    /// Construct the tool without starting verification or touching storage.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}
impl<H> Default for UpdateGoalTool<H> {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl<H: Host + 'static> Tool for UpdateGoalTool<H> {
    fn id(&self) -> &str {
        "update_goal"
    }
    fn name(&self) -> &str {
        "Update Goal"
    }
    fn description(&self) -> &str {
        "Request verified completion or report an external blocker. Blocked requires the same blocker on three consecutive runtime goal turns with new evidence each turn, followed by independent opposition review covering every requirement. Repeated calls in one turn do not count. Until accepted keep working on anything still actionable. Difficulty, time, and remaining work are not blockers."
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{
            "status":{"type":"string","enum":["complete","blocked"]},
            "evidence":{"type":"string","description":"Concrete commands, observed results, workarounds attempted, and why every remaining requirement is blocked. New evidence is required each turn."},
            "blocker":{"type":"string","description":"Required for blocked: the stable external condition, identical across the three goal turns. Not a turn number or a plan."},
            "blocker_kind":{"type":"string","enum":["external_outage","unavailable_dependency","authorization","task_local"],"description":"Required for blocked. Authorization waits (including expired identity requiring administrator renewal) and task-local blockers cannot block the whole goal; request the needed action and continue authorized work."}
        },"required":["status","evidence"]})
    }
    async fn execute(&self, input: Value) -> Result<ToolResult> {
        super::run::run::<H>(serde_json::from_value(input)?).await
    }
}
