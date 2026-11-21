//! Roo-style Human Relay provider and TUI copy/paste dialog.
//!
//! Enables zero-API-key agent turns by copying rendered prompts to the
//! clipboard and collecting responses pasted from ChatGPT, Claude, or Gemini web.

pub mod action;
pub mod command;
mod cursor;
pub mod draft;
mod draft_buffer;
mod draft_edit;
pub mod error;
pub mod modes;
pub mod prompt;
pub mod provider;
pub mod runtime;
pub mod view;

#[cfg(test)]
mod tests;

pub use action::RelayAction;
pub use draft::{Focus, PromptMode, RelayDraft};
pub use error::RelayError;
pub use provider::HumanRelayProvider;
