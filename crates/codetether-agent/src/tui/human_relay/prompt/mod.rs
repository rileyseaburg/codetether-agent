//! Roo-style prompt construction for Web AI copy/paste relay.

mod message;
mod parts;
mod tools;

use anyhow::{Result, bail};
use codetether_provider_core::{Message, Role, ToolDefinition};

/// Rendered prompt variants for a Human Relay turn.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::prompt::build_prompts;
/// use codetether_provider_core::{ContentPart, Message, Role};
/// let msg = Message { role: Role::User, content: vec![ContentPart::Text { text: "Hi".into() }] };
/// let prompts = build_prompts(&[msg], &[]).unwrap();
/// assert!(prompts.delta_prompt.contains("Hi"));
/// ```
#[derive(Debug, Clone)]
pub struct RelayPrompts {
    /// Smart prompt: full context on first turn, delta messages on follow-ups.
    pub delta_prompt: String,
    /// Complete system instructions, tool catalog, and conversation history.
    pub full_prompt: String,
}

/// Render `delta_prompt` and `full_prompt` from conversation history and tools.
///
/// # Errors
/// Returns an error if `messages` contains no relayable content.
pub fn build_prompts(messages: &[Message], tools: &[ToolDefinition]) -> Result<RelayPrompts> {
    if messages.is_empty() {
        bail!("No message to relay");
    }
    let full_prompt = assemble_full(messages, tools);
    let delta_prompt = match messages.iter().rposition(|m| m.role == Role::Assistant) {
        None => full_prompt.clone(),
        Some(idx) => assemble_delta(&messages[idx + 1..], !tools.is_empty(), &full_prompt),
    };
    Ok(RelayPrompts {
        delta_prompt,
        full_prompt,
    })
}

fn assemble_full(messages: &[Message], tools: &[ToolDefinition]) -> String {
    let mut sections = message::system_sections(messages);
    if let Some(tool_block) = tools::render_catalog(tools) {
        sections.push(tool_block);
    }
    let turns = message::turn_sections(messages);
    if !turns.is_empty() {
        sections.push(turns.join("\n\n"));
    }
    sections.join("\n\n")
}

fn assemble_delta(tail: &[Message], has_tools: bool, fallback: &str) -> String {
    let turns = message::turn_sections(tail);
    if turns.is_empty() {
        return fallback.to_string();
    }
    let mut out = turns.join("\n\n");
    if has_tools {
        out.push_str(
            "\n\n(If calling a tool, emit <tool_call>{\"name\":\"...\",\"arguments\":{...}}</tool_call>; otherwise reply normally.)",
        );
    }
    out
}
