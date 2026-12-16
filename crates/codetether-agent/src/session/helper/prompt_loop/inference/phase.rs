//! Pick a default only from the last complete round of actual tool feedback.
use codetether_provider_core::{ContentPart, Message, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Plan,
    Inspect,
    Implement,
    Verify,
    Recover,
}

impl Phase {
    pub(super) fn thinking(self) -> bool {
        !matches!(self, Self::Inspect | Self::Verify)
    }
}

pub(super) fn select(history: &[Message]) -> Phase {
    let mut phase = None;
    for message in history.iter().rev().take_while(|m| m.role == Role::Tool) {
        for part in &message.content {
            let ContentPart::ToolResult { content, .. } = part else {
                return Phase::Implement;
            };
            let mut lines = content.lines();
            if lines.next() != Some("Tool call feedback") {
                return Phase::Implement;
            }
            let tool = lines.next().and_then(|s| s.strip_prefix("- tool: "));
            if lines.next() != Some("- status: success") {
                return Phase::Recover;
            }
            let next = match tool {
                Some("list" | "list_tools" | "glob" | "grep" | "get_goal" | "write_stdin") => {
                    Phase::Inspect
                }
                Some("apply_patch" | "edit" | "write" | "multiedit") => Phase::Verify,
                _ => Phase::Implement,
            };
            if phase.is_some_and(|current| current != next) {
                return Phase::Implement;
            }
            phase = Some(next);
        }
    }
    phase.unwrap_or(Phase::Plan)
}

#[cfg(test)]
mod tests;
