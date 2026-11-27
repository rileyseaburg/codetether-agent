//! Separately owned journal storage with immutable task requirements.
//!
//! [`Store`] validates operations and invokes an independent [`Reviewer`] for
//! task completion. The Unix server authenticates callers by kernel peer UID.
mod append;
mod handle;
mod import;
pub mod review;
mod review_owner;
mod review_control;
mod review_control_source;
pub use review_control_source::{ReviewControl, ReviewControlSource};
mod review_owner_command;
mod command_runner;
mod review_request;
mod review_submit;
mod review_dispatch;
pub use review_owner::ReviewOwner;
mod review_recovery;
mod review_recovery_control;
mod review_process;
mod review_spawn;
mod review_async;
mod review_async_process;
mod review_control_pipe;
#[cfg(unix)]
mod review_control_driver;
mod review_reply;
mod review_progress_pipe;
#[cfg(target_os = "linux")]
pub mod server;
mod store;
mod validation;
pub use review::Reviewer;
pub use store::Store;