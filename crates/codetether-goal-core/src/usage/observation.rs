//! Strict, versioned identity for one observed provider charge.
use anyhow::{Result, ensure};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Version {
    #[serde(rename = "goal-usage-v1")]
    V1,
}

/// An incurred charge; the owner, not the helper, chooses goal and execution.
/// # Examples
/// ```text
/// use codetether_goal_core::usage::UsageObservation;
/// assert!(UsageObservation::new("goal-1".into(), "review-1:1".into(), 2, 10).is_ok());
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageObservation {
    version: Version,
    pub(crate) at: DateTime<Utc>,
    pub(crate) goal_id: String,
    pub(crate) execution: String,
    pub(crate) sequence: u64,
    pub(crate) tokens: i64,
}

impl UsageObservation {
    /// Construct a charge without authorizing execution or reserving a budget.
    /// # Arguments
    /// `goal_id` and `execution` are retained owner identities; `sequence` is the
    /// positive transport counter and `tokens` is observed, nonnegative usage.
    /// # Returns
    /// The versioned charge, ready for atomic journal validation and append.
    /// # Errors
    /// Rejects blank/oversized identities, zero sequence or negative usage.
    /// # Examples
    /// See the [`UsageObservation`] example.
    pub fn new(goal_id: String, execution: String, sequence: u64, tokens: i64) -> Result<Self> {
        let value = Self {
            version: Version::V1,
            at: Utc::now(),
            goal_id,
            execution,
            sequence,
            tokens,
        };
        value.validate()?;
        Ok(value)
    }

    pub(super) fn validate(&self) -> Result<()> {
        for id in [&self.goal_id, &self.execution] {
            ensure!(
                !id.trim().is_empty() && id.len() <= 4096,
                "USAGE_ID_INVALID"
            );
        }
        ensure!(self.sequence > 0 && self.tokens >= 0, "USAGE_VALUE_INVALID");
        Ok(())
    }
}
