//! Detect hidden-only assistant output and supply continuation guidance.
use codetether_provider_core::{ContentPart, FinishReason};

const FINAL_NUDGE: &str = "This is the last retry. Make one small, complete tool call now if work remains. Otherwise give a brief visible answer or state the blocker.";
const LENGTH_NUDGE: &str = "The response reached its output limit before a visible answer or tool call. Keep reasoning brief and return one small, complete tool call or a concise visible answer.";

pub(super) fn instruction(nudge: &'static str, last: bool, reason: FinishReason) -> &'static str {
    match (last, reason) {
        (true, _) => FINAL_NUDGE,
        (_, FinishReason::Length) => LENGTH_NUDGE,
        _ => nudge,
    }
}

const NUDGE: &str = "Your last response contained only reasoning. Continue with a visible answer or a complete tool call.";
/// Return corrective text only for a nonempty hidden-reasoning-only response.
/// # Arguments
/// * `parts` — Content parts from the assistant response.
/// # Returns
/// The established continuation nudge, or None when visible content exists.
/// # Examples
/// ```
/// assert!(codetether_prompt_loop::response::thinking_only_nudge(&[]).is_none());
/// ```
pub fn thinking_only_nudge(parts: &[ContentPart]) -> Option<&'static str> {
    if !is_thinking_only(parts) {
        return None;
    }
    Some(NUDGE)
}

fn is_thinking_only(parts: &[ContentPart]) -> bool {
    let mut saw_hidden = false;
    for part in parts {
        match part {
            ContentPart::Thinking { text, signature } => {
                saw_hidden |= !text.trim().is_empty() || signature.is_some();
            }
            ContentPart::Text { text } if text.trim().is_empty() => {}
            _ => return false,
        }
    }
    saw_hidden
}
#[cfg(test)]
#[path = "thinking_tests.rs"]
mod tests;
