//! Bounded transcript preparation and prompt-time local recall evidence.
//!
//! [flatten_messages] produces a budgeted transcript for recall consumers.
//! [message] checks the caller's prior-context decision before querying earlier
//! history in this session. [Source] supplies inputs without storage ownership.
mod flatten;
mod parts;
mod prefetch;
mod source;
mod visible;
pub use flatten::{flatten_messages, flatten_messages_with_budget};
pub use prefetch::message;
pub use source::Source;
#[cfg(test)]
mod prefetch_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod visible_tests;

/// Implementation support for application-local session binding.
#[doc(hidden)]
pub mod session_binding;
