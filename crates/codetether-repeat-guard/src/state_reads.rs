//! Bound identical task-state polls until new evidence or human input arrives.
use super::ProgressLedger;
impl ProgressLedger {
    pub(super) fn repeated_state_read(
        &self,
        tool: &str,
        input: &serde_json::Value,
    ) -> Option<String> {
        let state_read = tool == "get_goal"
            || (tool == "session_task" && input["action"].as_str() == Some("list"));
        if !state_read {
            return None;
        }
        let signature = super::ledger_signature::signature(tool, input);
        self.records.iter().rev().find(|record| record.signature == signature)
            .filter(|record| record.epoch == self.epoch && !record.failed && record.repeats >= 3)
            .map(|_| "REPEATED_STATE_READ: This task-state read has returned the same result repeatedly. Use the already returned state to record the known correction or advance the next concrete task; obtain new evidence before polling unchanged state again.".into())
    }
}
