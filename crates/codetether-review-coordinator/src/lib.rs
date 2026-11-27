//! Durable admission and execution of independent task reviews.
//!
//! [`Coordinator`] accepts requests into a [`codetether_goal_core::TaskLog`],
//! returns before provider work, and records a fenced terminal result later.
//! [`Runner`] supplies trusted snapshots and independent verification; callers
//! must not interpret an accepted request as a completed task.
mod admission;
mod bound_inputs;
mod claim;
mod control;
mod coordinator;
mod execution;
mod fence_watch;
mod fair_slots;
mod pause_watch;
mod progress_bridge;
mod progress_decode;
mod finalize;
mod input_source;
mod limits;
mod managed_inputs;
mod ownership;
mod observation;
mod parent_cancel;
mod progress;
mod progress_retire;
mod query;
mod recovery;
mod runner;
mod schedule;
mod storage;
mod storage_update;
mod submit;
mod worker;
mod worker_slot;
/// Identifier-free operator diagnostics, separate from completion authority.
pub mod telemetry;
pub use coordinator::Coordinator;
pub use bound_inputs::BoundInputs;
pub use input_source::{InputSource, ReviewInputs};
pub use limits::Limits;
pub use managed_inputs::ManagedInputs;
pub use runner::{Outcome, Runner};