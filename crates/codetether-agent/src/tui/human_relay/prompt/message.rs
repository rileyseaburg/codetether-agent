//! Format conversation [`Message`] blocks into plain text.

use super::parts::render_parts;
use codetether_provider_core::{Message, Role};

pub(super) fn system_sections(messages: &[Message]) -> Vec<String> {
    messages
        .iter()
        .filter(|m| matches!(m.role, Role::System | Role::Developer))
        .map(render_parts)
        .filter(|s| !s.is_empty())
        .collect()
}

pub(super) fn turn_sections(messages: &[Message]) -> Vec<String> {
    let non_sys: Vec<&Message> = messages
        .iter()
        .filter(|m| !matches!(m.role, Role::System | Role::Developer))
        .collect();
    let single_user = non_sys.len() == 1 && non_sys[0].role == Role::User;
    non_sys
        .into_iter()
        .filter_map(|m| {
            let body = render_parts(m);
            if body.is_empty() {
                return None;
            }
            if single_user {
                return Some(body);
            }
            let tag = match m.role {
                Role::User => "[User]",
                Role::Assistant => "[Assistant]",
                Role::Tool => "[Tool Result]",
                Role::System | Role::Developer => "[System]",
            };
            Some(format!("{tag}\n{body}"))
        })
        .collect()
}
