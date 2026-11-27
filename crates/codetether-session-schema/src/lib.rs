//! Shared session schema, serialization and data lifecycle operations.
//!
//! [declare_session!] defines the schema while keeping the generated type local
//! to the application that owns its inherent operations. [DEFAULT_MAX_STEPS]
//! supplies the established fallback for bounded delegated runs.
//! [impl_session_lifecycle!] adds construction, provenance and transcript methods.
mod checkpoint;
mod context;
mod context_tools;
mod declare;
mod header;
mod lifecycle;
mod models;
mod persistence;
mod storage;
mod title;
pub use header::{HeaderSource, header};

/// Step budget for bounded delegated runs that do not specify one.
/// Primary sessions may still run without a step limit.
pub const DEFAULT_MAX_STEPS: usize = 50;

/// Stable macro dependencies; not intended for direct application use.
#[doc(hidden)]
pub mod __private;
