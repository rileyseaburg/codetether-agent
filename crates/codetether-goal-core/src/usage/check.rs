//! Shared replay and serialized-write validation for idempotent charges.
use super::UsageObservation;
use crate::TaskState;
use anyhow::{Context, Result, ensure};

impl TaskState {
    /// Check whether a charge is new without mutating state.
    /// # Arguments
    /// `charge` contains the original goal/execution identity and observed usage.
    /// # Returns
    /// `true` requires one durable append; `false` is an identical prior charge.
    /// # Errors
    /// Rejects invalid history, absent goals, key conflicts and token overflow.
    /// # Examples
    /// ```text
    /// use codetether_goal_core::{TaskState, usage::UsageObservation};
    /// let charge = UsageObservation::new("absent".into(), "review:1".into(), 1, 10).unwrap();
    /// assert!(TaskState::default().check_usage(&charge).is_err());
    /// ```
    pub fn check_usage(&self, charge: &UsageObservation) -> Result<bool> {
        self.usage.ensure_valid()?;
        charge.validate()?;
        let goal = self
            .usage
            .goals
            .get(&charge.goal_id)
            .context("USAGE_GOAL_NOT_FOUND")?;
        if let Some(previous) = goal
            .executions
            .get(&charge.execution)
            .and_then(|entries| entries.get(&charge.sequence))
        {
            ensure!(*previous == charge.tokens, "USAGE_IDEMPOTENCY_CONFLICT");
            return Ok(false);
        }
        goal.total
            .checked_add(charge.tokens)
            .context("USAGE_TOKEN_OVERFLOW")?;
        if let Some(current) = self.goal.as_ref().filter(|goal| goal.id == charge.goal_id) {
            current
                .tokens_used
                .checked_add(charge.tokens)
                .context("USAGE_TOKEN_OVERFLOW")?;
        }
        Ok(true)
    }

    /// Require an original goal binding, even if another goal is now current.
    /// # Errors
    /// Rejects invalid usage history and goals never accepted in this journal.
    pub fn ensure_usage_goal(&self, id: &str) -> Result<()> {
        self.usage.ensure_valid()?;
        ensure!(self.usage.goals.contains_key(id), "USAGE_GOAL_NOT_FOUND");
        Ok(())
    }
}
