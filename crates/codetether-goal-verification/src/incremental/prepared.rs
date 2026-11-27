//! Prepare offered receipts without accepting their claims as task completion.
use super::{Candidate, CoveragePlan, ReceiptProvider, RequirementKind, VERSION};
use anyhow::{Result, ensure};
use codetether_goal_core::Task;
use std::{collections::BTreeMap, sync::Arc};
/// An owner-bound plan and checked receipt candidates for one independent review.
/// # Examples
/// `PreparedReview::new(&saved_task, plan, trusted_provider).await?` prepares only;
/// it neither runs a model nor commits a task transition.
#[derive(Clone)]
pub struct PreparedReview {
    pub(crate) plan: CoveragePlan,
    pub(crate) candidates: BTreeMap<String, Candidate>,
    pub(crate) provider: Arc<dyn ReceiptProvider>,
}
impl PreparedReview {
    /// Resolve current receipt candidates for individual obligations only.
    /// # Errors
    /// Rejects task drift, provider errors, category mismatch and oversized context.
    pub async fn new(
        task: &Task,
        plan: CoveragePlan,
        provider: Arc<dyn ReceiptProvider>,
    ) -> Result<Self> {
        let mut result = Self {
            plan,
            provider,
            candidates: BTreeMap::new(),
        };
        result.check_task(task)?;
        for requirement in &result.plan.requirements {
            if requirement.kind == RequirementKind::Requirement
                && let Some(candidate) = result.provider.candidate(requirement).await?
            {
                ensure!(
                    !candidate.bundle.is_empty()
                        && candidate.observation.required_level == requirement.proof_level
                        && candidate.observation.observed_level == requirement.proof_level,
                    "REVIEW_RECEIPT_CATEGORY_MISMATCH"
                );
                result.candidates.insert(requirement.id.clone(), candidate);
            }
        }
        result.prompt()?;
        Ok(result)
    }
    pub(crate) fn check_task(&self, task: &Task) -> Result<()> {
        ensure!(
            task.id == self.plan.task_id && task.content == self.plan.task_text,
            "REVIEW_COVERAGE_TASK_CHANGED"
        );
        Ok(())
    }
    /// Encode the full original coverage plan and candidates as untrusted data.
    /// # Errors
    /// Rejects unencodable or oversized data instead of truncating requirements.
    pub fn prompt(&self) -> Result<String> {
        let value = serde_json::to_string(&serde_json::json!({"version": VERSION,
            "plan_digest": self.plan.digest()?, "plan": self.plan, "candidates": self.candidates}))?;
        ensure!(
            value.len() <= 1_048_576,
            "REVIEW_COVERAGE_CONTEXT_TOO_LARGE"
        );
        Ok(value)
    }
}
