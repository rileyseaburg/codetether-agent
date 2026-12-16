//! Parsing and finish-reason selection for buffered completions.
use crate::{CompletionResponse, ContentPart, Message, Role};
use anyhow::{Context, Result};

pub(crate) fn parse(text: &str) -> Result<CompletionResponse> {
    let response: crate::response_wire::ZaiResponse =
        serde_json::from_str(text).context("Failed to parse Z.AI response")?;
    let choice = response
        .choices
        .into_iter()
        .next()
        .context("No choices in Z.AI response")?;
    let content = crate::response_content::convert(choice.message);
    let has_tool_calls = content
        .iter()
        .any(|part| matches!(part, ContentPart::ToolCall { .. }));
    let finish_reason = crate::completion::finish(choice.finish_reason.as_deref(), has_tool_calls);
    Ok(CompletionResponse {
        message: Message {
            role: Role::Assistant,
            content,
        },
        usage: response
            .usage
            .as_ref()
            .map(crate::usage::convert)
            .unwrap_or_default(),
        finish_reason,
    })
}
