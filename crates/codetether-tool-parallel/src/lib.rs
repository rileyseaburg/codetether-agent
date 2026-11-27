//! Ordered read-only tool batches with concurrent execution and session recording.
//!
//! [plan] preserves exclusive barriers between contiguous read-only groups.
//! [try_execute] prepares and saves through [Host], runs tools through the
//! execution host, then checkpoints each [Output] as it completes. Tool call IDs
//! correlate results even when sibling reads complete out of order.
mod eligibility;
mod host;
mod job;
mod plan;
mod prepare;
mod record;
mod record_output;
mod result;
mod run;
mod single;
pub use host::Host;
pub use plan::{Batch, build as plan};
pub use record::try_execute;
pub use result::Output;
#[cfg(test)]
mod plan_tests;

mod finish;

/// Ordered plan execution with sequential fallback and early stopping.
pub mod dispatch;
