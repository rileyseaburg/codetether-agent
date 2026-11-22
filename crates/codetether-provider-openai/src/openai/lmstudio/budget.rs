//! Conservative text budget at the final provider request boundary.
//!
//! Without the model's tokenizer, count one token per serialized UTF-8 byte
//! (not the optimistic chars/4 heuristic), plus template/framing headroom.
//! Include system/developer messages, tools, tool results and output. Reject
//! media rather than pretending a short image URL implies a small token cost.
use super::*;
use anyhow::ensure;
use serde_json::json;

pub(super) fn output_ceiling(capacity: usize) -> usize {
    (capacity / 4).clamp(1, 1024)
}

pub(super) fn cap_output(request: &mut CompletionRequest, capacity: usize) -> Result<()> {
    ensure!(
        !request
            .messages
            .iter()
            .flat_map(|message| &message.content)
            .any(|part| matches!(part, ContentPart::Image { .. } | ContentPart::File { .. })),
        "LM Studio context guard cannot safely size image/file inputs; use text-only input"
    );
    let messages = OpenAIProvider::convert_messages(&request.messages)?;
    let tools = OpenAIProvider::convert_tools(&request.tools)?;
    let framing = 256usize
        .saturating_add(messages.len().saturating_mul(32))
        .saturating_add(tools.len().saturating_mul(64));
    let prompt = serde_json::to_vec(&json!({"messages": messages, "tools": tools}))?
        .len()
        .saturating_add(framing);
    let available = capacity.saturating_sub(prompt);
    ensure!(
        available > 0,
        "LM Studio context budget exceeded for '{}': conservative input budget {prompt} tokens, loaded capacity {capacity}; shorten history/system prompt or reduce tools before retrying",
        request.model
    );
    let requested = request
        .max_tokens
        .unwrap_or_else(|| output_ceiling(capacity));
    ensure!(requested > 0, "LM Studio max_tokens must be positive");
    request.max_tokens = Some(requested.min(output_ceiling(capacity)).min(available));
    Ok(())
}
