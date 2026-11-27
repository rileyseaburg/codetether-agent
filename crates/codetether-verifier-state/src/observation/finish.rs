//! Terminal reviewer outcome; never a durable task-completion transition.
use super::{RunState, Ticket};
use crate::Verdict;
impl Ticket {
    /// Record a verdict or execution error and completion timestamp.
    pub fn finish(&mut self, report: &anyhow::Result<String>) {
        let verdict = match report.as_deref() {
            Ok(report) => Verdict::parse(report),
            Err(error) => Verdict::Unavailable {
                findings: error.to_string(),
            },
        };
        self.finish_verdict(&verdict);
    }
    /// Record an already checked structured outcome, without parsing fabricated prose.
    /// This is observation telemetry only, never permission to complete a task.
    /// # Examples
    /// `ticket.finish_verdict(&verdict)` follows the selected policy's validation.
    pub fn finish_verdict(&mut self, verdict: &Verdict) {
        self.record.state = match verdict {
            Verdict::Pass => RunState::Pass,
            Verdict::Fail { .. } => RunState::Fail,
            Verdict::Unavailable { .. } => RunState::Unavailable,
        };
        self.progress.stage(match self.record.state {
            RunState::Pass => super::ReviewStage::Passed,
            RunState::Fail => super::ReviewStage::Failed,
            RunState::Resolving | RunState::Running | RunState::Unavailable => {
                super::ReviewStage::Unavailable
            }
        });
        self.record.finished_at = Some(chrono::Utc::now());
        self.store.publish(&self.record);
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if self.record.finished_at.is_none() {
            self.finish(&Err(anyhow::anyhow!("verification cancelled")));
        }
    }
}
