//! Parse `CaGenerateContentResponse` JSON into `CompletionResponse`.
use anyhow::{Context, Result};
use codetether_provider_core::{CompletionResponse, FinishReason, Message, Role};

pub(crate) mod parts;
pub(crate) mod usage;
pub(crate) mod wire;

/// Parse a raw Code Assist `generateContent` JSON body.
///
/// # Errors
/// Returns an error if the body is invalid JSON or lacks a response candidate.
pub fn parse_str(raw: &str) -> Result<CompletionResponse> {
    let envelope: wire::CaGenerateContentResponse =
        serde_json::from_str(raw).context("Failed to parse Gemini CLI response JSON")?;
    let inner = envelope
        .response
        .context("Gemini CLI response missing inner response object")?;
    let candidate = inner
        .candidates
        .into_iter()
        .next()
        .context("No candidates in Gemini CLI response")?;
    let raw_parts = candidate.content.map(|c| c.parts).unwrap_or_default();
    let (content, has_tool_calls) = parts::convert_parts(raw_parts);
    let finish_reason = map_finish_reason(candidate.finish_reason.as_deref(), has_tool_calls);
    Ok(CompletionResponse {
        message: Message {
            role: Role::Assistant,
            content,
        },
        usage: usage::convert(inner.usage_metadata.as_ref()),
        finish_reason,
    })
}

pub(crate) fn map_finish_reason(raw: Option<&str>, has_tool_calls: bool) -> FinishReason {
    if has_tool_calls {
        return FinishReason::ToolCalls;
    }
    match raw {
        Some("MAX_TOKENS") => FinishReason::Length,
        Some("SAFETY" | "RECITATION" | "BLOCKLIST" | "PROHIBITED_CONTENT") => {
            FinishReason::ContentFilter
        }
        _ => FinishReason::Stop,
    }
}
