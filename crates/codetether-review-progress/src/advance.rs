//! Atomic-in-lock event evolution, including exclusive timing accounting.
use crate::{
    ProgressError, ProgressEvent, Update,
    entry::{Entry, millis},
};
impl Entry {
    pub fn advance(&mut self, update: Option<Update>) -> Result<ProgressEvent, ProgressError> {
        if self.event.stage.is_terminal() {
            return Err(ProgressError::Terminal);
        }
        let sequence = self
            .event
            .sequence
            .checked_add(1)
            .ok_or(ProgressError::Sequence)?;
        let elapsed = millis(self.started.elapsed());
        self.timings.add(
            self.event.stage,
            elapsed.saturating_sub(self.event.elapsed_ms),
        );
        self.event.sequence = sequence;
        self.event.elapsed_ms = elapsed;
        self.event.emitted_at_ms = self.event.started_at_ms.saturating_add(elapsed);
        self.event.heartbeat = update.is_none();
        if let Some(update) = update {
            self.event.stage = update.stage;
            self.event.tool = update.tool;
            self.event.counts = update.counts;
            self.stage_offset_ms = elapsed;
            self.event.stage_started_at_ms = self.event.emitted_at_ms;
        }
        self.event.stage_elapsed_ms = elapsed.saturating_sub(self.stage_offset_ms);
        Ok(self.event.clone())
    }
}
