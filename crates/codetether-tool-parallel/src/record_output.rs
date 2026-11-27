//! Record one completed read without waiting for its siblings.
use crate::{Host, Output};
use codetether_prompt_policy::is_codesearch_no_match_output;
use codetether_provider_core::{ContentPart, Message, Role};

pub(super) fn append(session: &mut impl Host, out: Output, no_match_count: &mut u32) {
    let content = session.route(&out);
    let mut parts = vec![ContentPart::ToolResult {
        tool_call_id: out.tool_id,
        content,
    }];
    parts.extend(out.images);
    session.record(Message {
        role: Role::Tool,
        content: parts,
    });
    if is_codesearch_no_match_output(&out.tool_name, out.success, &out.content) {
        *no_match_count += 1;
    } else {
        *no_match_count = 0;
    }
}
