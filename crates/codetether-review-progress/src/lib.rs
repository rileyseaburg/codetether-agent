//! Bounded task-review progress, separate from authoritative durable state.
//!
//! [`ProgressHub`] retains the latest [`ProgressEvent`] for each admitted review
//! and broadcasts best-effort updates. Subscribe before querying snapshots;
//! discard older sequences after reconnect/lag. Terminal snapshots remain until
//! explicit handoff and [`ProgressHub::release`]. Nothing in this crate writes
//! files, authorizes completion, or forwards tool output/private reasoning.
//!
//! [`Update`] accepts only [`ReviewStage`], [`ToolKind`] and [`Counts`]. [`Id`]
//! bounds identifier storage; callers must not put secrets into identifiers.
//! [`Timings`] contains exclusive stage dwell totals with fixed metric keys.
//!
//! # Examples
//! ```
//! use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};
//! let hub = ProgressHub::new(32, 64).unwrap();
//! let id = Id::new("review-1").unwrap();
//! let mut receiver = hub.subscribe();
//! hub.admit(id.clone(), Id::new("task-1").unwrap()).unwrap();
//! hub.publish(&id, Update::stage(ReviewStage::Queued)).unwrap();
//! assert_eq!(receiver.try_recv().unwrap().sequence, 1);
//! assert_eq!(hub.latest(&id).unwrap().sequence, 2);
//! ```
mod admit;
mod advance;
mod construct;
mod entry;
mod error;
mod event;
mod heartbeat;
mod heartbeat_start;
mod hub;
mod id;
mod publish;
mod query;
mod release;
mod stage;
mod stage_methods;
mod timings;
mod update;
pub use error::ProgressError;
pub use event::ProgressEvent;
pub use heartbeat::Heartbeat;
pub use hub::ProgressHub;
pub use id::Id;
pub use stage::ReviewStage;
pub use timings::Timings;
pub use update::{Counts, ToolKind, Update};
