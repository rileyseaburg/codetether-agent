//! Retry decisions and corrective messages for provider responses.
//!
//! [BuildContext] borrows the current turn's inputs. [crate::LoopState] methods
//! update retry counters while callers retain transcript insertion and effects.
mod build;
mod build_evidence;
pub(crate) use build_evidence::BuildEvidence;
mod shorter;
mod watchdog;
pub use watchdog::NoProgress;
mod codesearch;
mod context;
mod exhaustion;
mod guidance;
mod native;
pub mod progress;
mod thinking;
mod thinking_error;
mod thinking_lengths;
mod thinking_log;
mod thinking_recovery;
pub use context::BuildContext;
pub use guidance::message as corrective_message;
pub use thinking::thinking_only_nudge;
pub use thinking_error::ThinkingOnlyExhausted;
