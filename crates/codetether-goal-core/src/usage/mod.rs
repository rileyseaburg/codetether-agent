//! Idempotent observations of incurred usage, not authorization to spend.
//!
//! [`UsageObservation`] binds one charge to an original goal and execution.
//! [`UsageLedger`] retains deduplication keys through goal replacement. Writers
//! call [`crate::TaskState::check_usage`] inside a journal transaction before
//! appending [`crate::TaskEvent::GoalUsage`]. Replay applies the same checks.
mod apply;
mod check;
mod ledger;
mod observation;
pub use ledger::UsageLedger;
pub use observation::UsageObservation;
