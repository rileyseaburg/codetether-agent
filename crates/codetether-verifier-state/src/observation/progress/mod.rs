//! Bounded execution metadata; no evidence, model output or completion authority.
//! A ticket supplies a cloneable reporter; only its latest execution is projected.
mod snapshot;
mod reporter;
mod publish;
mod updates;
pub use snapshot::ProgressSnapshot;
pub use reporter::ProgressReporter;
pub use codetether_review_progress::{Counts, ReviewStage, ToolKind};
