//! Message ordering and role dispatch.
use super::convert_helpers;
use codetether_provider_core::{ContentPart, Message, Role};
use serde_json::{Value, json};
mod assistant_msg;
mod text_msg;
mod tool_msg;
use assistant_msg::assistant_msg;
use std::collections::HashMap;
use text_msg::text_msg;

pub(crate) fn messages(msgs: &[Message]) -> Vec<Value> {
    let mut out = Vec::with_capacity(msgs.len());
    let mut pending = HashMap::new();
    for msg in msgs {
        match msg.role {
            Role::Assistant => {
                let (ids, calls) = convert_helpers::collect_calls(msg);
                out.push(assistant_msg(msg, calls));
                // Reserve adjacent replies even when a user message interrupts the turn.
                for id in ids {
                    pending.insert(id, out.len());
                    out.push(tool_msg::missing(id));
                }
            }
            Role::Tool => tool_msg::fill(msg, &mut pending, &mut out),
            Role::User | Role::System | Role::Developer => out.push(text_msg(msg)),
        }
    }
    out
}

#[cfg(test)]
mod tests;
