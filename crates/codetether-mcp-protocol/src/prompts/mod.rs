//! Prompt discovery, argument binding, and message content.
//! Use [`GetPromptParams`] to instantiate a template and [`GetPromptResult`] for its messages.

mod content;
mod definition;
mod get;
mod list;
mod message;

pub use content::PromptContent;
pub use definition::{McpPrompt, PromptArgument};
pub use get::{GetPromptParams, GetPromptResult};
pub use list::ListPromptsResult;
pub use message::{PromptMessage, PromptRole};
