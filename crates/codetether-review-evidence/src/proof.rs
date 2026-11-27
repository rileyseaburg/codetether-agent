//! Evidence categories deliberately have no total ordering.
use serde::{Deserialize, Serialize};
/// The kind of observation actually performed, not a confidence rank.
/// # Examples
/// ```
/// use codetether_review_evidence::ProofLevel;
/// assert_ne!(ProofLevel::MockedLocal, ProofLevel::LiveDeployment);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProofLevel {
    /// Source or local structural inspection.
    StaticLocal,
    /// A test backed by fixtures or fake services.
    MockedLocal,
    /// Focused execution representative of CI.
    FocusedCiLike,
    /// Observation of an actual running deployment.
    LiveDeployment,
    /// Observation of an actual external platform operation.
    RealPlatform,
}
impl ProofLevel {
    pub(crate) fn external(self) -> bool {
        matches!(self, Self::LiveDeployment | Self::RealPlatform)
    }
}
/// Independently observed outcome; partial/failing observations cannot be reused as passes.
/// # Examples
/// ```
/// use codetether_review_evidence::Verdict;
/// assert_ne!(Verdict::Pass, Verdict::Partial);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// All of this receipt's requirement was observed passing.
    Pass,
    /// The requirement failed.
    Fail,
    /// Only part of the requirement was observed.
    Partial,
}
