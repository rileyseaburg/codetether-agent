//! Legacy thread-local outcome query, superseded by each session result.
//!
//! Prompt execution no longer updates this flag. Read
//! [`super::SessionResult::budget_exhausted`] for the completed run instead.
#[deprecated(
    note = "Use SessionResult::budget_exhausted; prompt runs no longer update thread-local state"
)]
pub use codetether_step_limit::was_budget_exhausted;
