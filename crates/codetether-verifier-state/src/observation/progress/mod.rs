//! Bounded execution metadata; no evidence, model output or completion authority.
//! A ticket supplies a cloneable reporter; only its latest execution is projected.
mod publish;
mod reporter;
mod snapshot;
mod updates;
pub use codetether_review_progress::{Counts, ReviewStage, ToolKind};
pub use reporter::ProgressReporter;
pub use snapshot::ProgressSnapshot;
