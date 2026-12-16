//! Index resolution and argument-fragment helpers for Z.AI tool streaming.

#[path = "capture/mod.rs"]
pub mod capture;
#[path = "delta/mod.rs"]
pub mod delta;

use super::zai_stream_state::ZaiStreamToolState;
use super::zai_stream_types::ZaiStreamToolCall;
use serde_json::Value;
use std::collections::HashMap;

/// Normalize a streamed tool-call `arguments` value into a string fragment.
pub(crate) fn stream_tool_arguments_fragment(arguments: &Value) -> String {
    match arguments {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// Resolve the stable index for a streamed tool-call fragment, synthesizing a
/// new index when the provider omits one and no prior call can be matched.
pub(crate) fn resolve_tool_index(
    tc: &ZaiStreamToolCall,
    tool_states: &HashMap<usize, ZaiStreamToolState>,
    next_synthetic_index: &mut usize,
    last_seen_index: &mut Option<usize>,
) -> usize {
    let index = tc
        .index
        .or_else(|| {
            tc.id.as_ref().and_then(|id| {
                tool_states
                    .iter()
                    .find_map(|(idx, state)| (state.stream_id == *id).then_some(*idx))
            })
        })
        // A new ID starts another call unless it fills a missing identity.
        .or_else(|| {
            last_seen_index.filter(|idx| {
                tc.id.is_none()
                    || tool_states
                        .get(idx)
                        .is_some_and(|s| s.stream_id.starts_with("zai-tool-"))
            })
        })
        .unwrap_or_else(|| {
            while tool_states.contains_key(next_synthetic_index) {
                *next_synthetic_index += 1;
            }
            let idx = *next_synthetic_index;
            *next_synthetic_index += 1;
            idx
        });
    *last_seen_index = Some(index);
    index
}
