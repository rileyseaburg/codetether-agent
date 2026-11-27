//! Structurally safe input payloads: enums and counters only.
use crate::ReviewStage;
use serde::{Deserialize, Serialize};

/// Safe tool category, never an arbitrary tool name, command or output.
/// # Examples
/// ```
/// assert_eq!(serde_json::to_string(&codetether_review_progress::ToolKind::Test).unwrap(), "\"test\"");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    /// Read a file or artifact.
    Read,
    /// Search source or evidence.
    Search,
    /// Execute a verification test.
    Test,
    /// Inspect structured metadata.
    Inspect,
    /// Other tool, deliberately without an unbounded name field.
    Other,
}

/// Numeric progress counters supplied by the authoritative review adapter.
/// # Examples
/// ```
/// assert_eq!(codetether_review_progress::Counts::default().tools_finished, 0);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Counts {
    /// Known requirement count.
    pub requirements_total: u64,
    /// Requirements with an observed result.
    pub requirements_finished: u64,
    /// Tools started so far.
    pub tools_started: u64,
    /// Tools with an observed result.
    pub tools_finished: u64,
}

/// A stage transition with no text payload or credential-bearing fields.
/// # Examples
/// ```
/// use codetether_review_progress::{Update, ReviewStage};
/// assert_eq!(Update::stage(ReviewStage::Queued).tool, None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Update {
    /// Newly observed lifecycle stage.
    pub stage: ReviewStage,
    /// Optional finite tool category.
    #[serde(default)]
    pub tool: Option<ToolKind>,
    /// Current counters, not raw evidence.
    #[serde(default)]
    pub counts: Counts,
}
impl Update {
    /// Construct a stage update with empty counters and no tool category.
    pub fn stage(stage: ReviewStage) -> Self {
        Self {
            stage,
            tool: None,
            counts: Counts::default(),
        }
    }
}
