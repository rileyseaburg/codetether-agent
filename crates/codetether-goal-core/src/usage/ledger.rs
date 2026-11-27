//! Replay-only deduplication state retained across goal changes.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct GoalUsage {
    pub total: i64,
    pub executions: BTreeMap<String, BTreeMap<u64, i64>>,
}

/// Incurring a charge never clears its key when a goal stops or is replaced.
/// This projection is rebuildable from the authoritative journal, not a grant.
/// # Examples
/// ```text
/// assert!(codetether_goal_core::usage::UsageLedger::default().ensure_valid().is_ok());
/// ```
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UsageLedger {
    pub(super) goals: BTreeMap<String, GoalUsage>,
    pub(super) invalid: bool,
}

impl UsageLedger {
    /// Refuse execution or writes after a malformed/conflicting usage event.
    /// # Errors
    /// Returns `USAGE_HISTORY_INVALID` until authoritative history is resolved.
    pub fn ensure_valid(&self) -> Result<()> {
        ensure!(!self.invalid, "USAGE_HISTORY_INVALID");
        Ok(())
    }
    pub(crate) fn register_goal(&mut self, id: &str) {
        self.goals.entry(id.to_owned()).or_default();
    }
}
