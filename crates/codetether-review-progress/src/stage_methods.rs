//! Stable stage labels and terminal classification.
use crate::ReviewStage;
impl ReviewStage {
    /// Whether this stage is immutable once published.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Passed | Self::Failed | Self::Unavailable | Self::Cancelled | Self::Stale
        )
    }
    /// Stable low-cardinality label; never includes review or task identity.
    /// # Examples
    /// ```
    /// assert_eq!(codetether_review_progress::ReviewStage::Queued.label(), "queued");
    /// ```
    pub fn label(self) -> &'static str {
        match self {
            Self::Admitted => "admitted",
            Self::Queued => "queued",
            Self::Snapshot => "snapshot",
            Self::ProviderResolution => "provider_resolution",
            Self::ReviewStarted => "review_started",
            Self::RequirementStarted => "requirement_started",
            Self::ToolStarted => "tool_started",
            Self::ToolFinished => "tool_finished",
            Self::RequirementResult => "requirement_result",
            Self::Finalizing => "finalizing",
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Unavailable => "unavailable",
            Self::Cancelled => "cancelled",
            Self::Stale => "stale",
        }
    }
}
