//! A cached selection can grow only by whole tool rounds.
use crate::session::DerivedContext;
use codetether_context_policy::pages::ResidencyLevel;
use codetether_provider_core::{ContentPart, Message, Role};
use std::collections::HashSet;

pub(super) fn complete(messages: &[Message]) -> bool {
    let mut outstanding = HashSet::new();
    for message in messages {
        match message.role {
            Role::Assistant if outstanding.is_empty() => {
                for part in &message.content {
                    if let ContentPart::ToolCall { id, .. } = part
                        && !outstanding.insert(id.as_str())
                    {
                        return false;
                    }
                }
                if outstanding.is_empty() {
                    return false;
                }
            }
            Role::Tool if !outstanding.is_empty() && !message.content.is_empty() => {
                for part in &message.content {
                    let ContentPart::ToolResult { tool_call_id, .. } = part else {
                        return false;
                    };
                    if !outstanding.remove(tool_call_id.as_str()) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
    }
    !messages.is_empty() && outstanding.is_empty()
}

pub(super) fn extend(context: &mut DerivedContext, suffix: &[Message]) {
    context.messages.extend_from_slice(suffix);
    context.origin_len += suffix.len();
    context
        .resolutions
        .extend(std::iter::repeat_n(ResidencyLevel::Full, suffix.len()));
    context.provenance.push("local_tool_tail".into());
}

#[cfg(test)]
mod tests;
