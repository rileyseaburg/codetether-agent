//! One persisted verifier decision on a goal transition.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Durable record of a single verification, stored in the verdict log.
///
/// # Examples
///
/// ```rust
/// use codetether_goal_verification::VerdictRecord;
///
/// let r = VerdictRecord::new("g1", "complete", false, "bedrock/m", "VERDICT: FAIL");
/// assert!(!r.passed && !r.escalated);
/// assert_eq!(r.report_sha256.len(), 64);
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerdictRecord {
    /// When the verdict was recorded.
    pub at: DateTime<Utc>,
    /// Goal the verdict applies to.
    pub goal_id: String,
    /// Claimed transition (`complete` or `blocked`).
    pub claimed: String,
    /// Whether the verifier returned PASS.
    pub passed: bool,
    /// Verifier identity, usually its model.
    pub verifier: String,
    /// SHA-256 of the full verifier report.
    pub report_sha256: String,
    /// Marks the attempt cap being hit; resets the rejection count.
    #[serde(default)]
    pub escalated: bool,
    /// Infrastructure/protocol failure, excluded from the rejection budget.
    #[serde(default)]
    pub unavailable: bool,
    /// Retained verifier report or refusal details; absent in older journals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<String>,
    /// Revision reviewed, preventing feedback from leaking into replacement scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_updated_at: Option<DateTime<Utc>>,
    /// Worker-submitted evidence, not an independent statement of fact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

impl VerdictRecord {
    /// Build a record for a completed verification.
    /// # Arguments
    /// * `goal` - Reviewed goal identifier.
    /// * `claimed` - Requested terminal status.
    /// * `passed` - Whether verification passed.
    /// * `verifier` - Captured execution identity.
    /// * `report` - Full verifier report used for hashing and failure feedback.
    /// # Returns
    /// A timestamped record with default escalation and availability flags.
    /// # Examples
    /// ```
    /// let record = codetether_goal_verification::VerdictRecord::new("g", "complete", true, "model", "VERDICT: PASS");
    /// assert!(record.passed);
    /// ```
    pub fn new(goal: &str, claimed: &str, passed: bool, verifier: &str, report: &str) -> Self {
        Self {
            at: Utc::now(),
            goal_id: goal.into(),
            claimed: claimed.into(),
            passed,
            verifier: verifier.into(),
            report_sha256: hex::encode(Sha256::digest(report.as_bytes())),
            escalated: false,
            unavailable: false,
            findings: (!passed).then(|| report.to_string()),
            goal_updated_at: None,
            evidence: None,
        }
    }
}
