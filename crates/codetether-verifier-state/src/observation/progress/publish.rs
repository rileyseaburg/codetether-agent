//! Ordered publications never replace routing identity or a newer execution.
use super::{ProgressReporter, ReviewStage, ToolKind};
use std::time::Instant;
impl ProgressReporter {
    pub(super) fn advance(&self, stage: Option<ReviewStage>, tool: Option<ToolKind>) {
        let mut state = self.state.lock();
        if state.snapshot.stage.is_terminal() {
            return;
        }
        let Some(sequence) = state.snapshot.sequence.checked_add(1) else {
            return;
        };
        let now = Instant::now();
        if let Some(stage) = stage {
            if stage != state.snapshot.stage {
                state.stage_started = now;
            }
            state.snapshot.stage = stage;
            state.snapshot.tool = tool;
            if stage == ReviewStage::ToolStarted {
                state.snapshot.counts.tools_started =
                    state.snapshot.counts.tools_started.saturating_add(1);
            } else if stage == ReviewStage::ToolFinished {
                state.snapshot.counts.tools_finished =
                    state.snapshot.counts.tools_finished.saturating_add(1);
            }
        }
        state.snapshot.sequence = sequence;
        state.snapshot.heartbeat = stage.is_none();
        state.snapshot.elapsed_ms = now
            .duration_since(state.started)
            .as_millis()
            .min(u64::MAX as u128) as u64;
        state.snapshot.stage_elapsed_ms = now
            .duration_since(state.stage_started)
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let mut latest = self.store.0.write();
        if let Some(record) = latest
            .as_mut()
            .filter(|item| item.verification_id == self.id)
        {
            record.progress = state.snapshot.clone();
        }
        drop(latest);
        if let Some(route) = &self.route {
            route.send(serde_json::json!({ "verifier_progress": {
                "version": 1, "verification_id": &self.id, "progress": &state.snapshot,
            }}));
        }
    }
}
