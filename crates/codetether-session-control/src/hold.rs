//! Typed human holds, distinct from cancellation and exhausted budgets.
use std::fmt;

/// A resumable human hold that delegated work may wait out under its deadline.
///
/// Budget, usage, storage and policy failures must not use this type: those
/// errors stop execution rather than waiting for an implicit retry.
///
/// # Examples
/// Match `ExecutionHold::Paused` for an explicit pause, or
/// `ExecutionHold::AnswerReview` for a pending human answer decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutionHold {
    /// The human explicitly paused the owning goal.
    Paused,
    /// The human has not resolved an answer-review hold.
    AnswerReview,
}

impl fmt::Display for ExecutionHold {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Paused => concat!(
                "Goal execution is paused; in the TUI use F8 or /goal inspect ",
                "for details and status controls"
            ),
            Self::AnswerReview => "Goal paused for answer review; submit /continue to resume",
        })
    }
}

impl std::error::Error for ExecutionHold {}
