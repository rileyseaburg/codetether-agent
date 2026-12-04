//! Gemini Web conversation-history rendering.

#[path = "capture.rs"]
mod capture;
mod catalog;
mod correction;
mod dedupe;
mod part;
mod protocol;
mod retry;
mod window;

use anyhow::Result;
use codetether_provider_core::{Message, Role, ToolDefinition};
pub use correction::{correction, retry_after_extension_refusal};

/// Render messages using the same XML protocol expected from model responses.
pub fn render(messages: &[Message], tools: &[ToolDefinition]) -> Result<String> {
    let catalog = catalog::render(tools)?;
    let overhead = protocol::overhead(catalog.len()) + retry::RESERVE_BYTES;
    let history_limit = window::MAX_BYTES.saturating_sub(overhead);
    let history = render_bounded(messages, history_limit);
    let rendered = protocol::wrap(&catalog, &history);
    capture::record("prompt", &rendered);
    Ok(rendered)
}

pub fn retry(original: &str, error: &str) -> String {
    retry::render(original, error)
}

pub fn render_bounded(messages: &[Message], max_bytes: usize) -> String {
    let rendered = messages.iter().map(render_message).collect::<Vec<_>>();
    let (messages, rendered) = dedupe::system_messages(messages, rendered);
    window::fit(&messages, rendered, max_bytes).join("\n")
}

fn render_message(message: &Message) -> String {
    let role = match message.role {
        Role::System | Role::Developer => "System",
        Role::User => "User",
        Role::Assistant => "Assistant",
        Role::Tool => "Tool",
    };
    let body = message
        .content
        .iter()
        .filter_map(part::render)
        .collect::<Vec<_>>()
        .join("\n");
    format!("{role}: {body}")
}
