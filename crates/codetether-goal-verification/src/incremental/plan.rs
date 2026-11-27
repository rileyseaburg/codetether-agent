//! Stable task/coverage bindings established before invoking a receipt-aware model.
use super::{Requirement, RequirementKind};
use anyhow::{Result, ensure};
use codetether_goal_core::Task;
use codetether_review_evidence::Digest;
use serde::Serialize;
use std::collections::BTreeSet;
/// Owner-created plan; not deserializable from a model or a wire request.
/// # Examples
/// `CoveragePlan::new(&saved_task, obligations)?` requires an exact whole-task node.
#[derive(Clone, Debug, Serialize)]
pub struct CoveragePlan {
    pub(crate) task_id: String,
    pub(crate) task_text: String,
    pub(crate) requirements: Vec<Requirement>,
}
impl CoveragePlan {
    /// Bind a complete owner-derived map to the unmodified original saved task.
    /// # Errors
    /// Rejects duplicate/empty IDs, empty text, oversized plans, or a missing,
    /// repeated or rewritten whole-journey obligation. Completeness is owner-owned.
    pub fn new(task: &Task, requirements: Vec<Requirement>) -> Result<Self> {
        ensure!(
            !requirements.is_empty() && requirements.len() <= 128,
            "REVIEW_COVERAGE_SIZE"
        );
        let mut ids = BTreeSet::new();
        let mut whole = 0;
        for requirement in &requirements {
            ensure!(
                !requirement.id.trim().is_empty()
                    && requirement.id.len() <= 256
                    && ids.insert(&requirement.id)
                    && !requirement.text.trim().is_empty(),
                "REVIEW_COVERAGE_INVALID"
            );
            if requirement.kind == RequirementKind::WholeJourney {
                ensure!(
                    requirement.text == task.content,
                    "REVIEW_COVERAGE_TASK_CHANGED"
                );
                whole += 1;
            }
        }
        ensure!(whole == 1, "REVIEW_COVERAGE_JOURNEY_REQUIRED");
        let plan = Self {
            task_id: task.id.clone(),
            task_text: task.content.clone(),
            requirements,
        };
        ensure!(
            serde_json::to_vec(&plan)?.len() <= 262_144,
            "REVIEW_COVERAGE_SIZE"
        );
        Ok(plan)
    }
    /// Digest the complete map and original task identity, preserving order/text.
    /// # Errors
    /// Returns a serialization failure; no partial identity is returned.
    pub fn digest(&self) -> Result<String> {
        Ok(Digest::of(&serde_json::to_vec(self)?).hex())
    }
}
