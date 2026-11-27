//! Harness-owned metadata for the most recently started verification in this process.

mod store;
mod ticket;
mod start;
mod finish;
mod types;
mod progress;
pub use progress::{Counts, ProgressReporter, ProgressSnapshot, ReviewStage, ToolKind};
#[cfg(test)]
mod progress_tests;
pub use store::{ObservationStore, shared_observations};
pub use ticket::Ticket;
pub use types::{Observation, RunState};

#[cfg(test)]
mod tests;
