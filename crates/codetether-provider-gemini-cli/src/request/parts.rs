//! Convert individual `ContentPart` items into Vertex/Code Assist Gemini parts.
use codetether_provider_core::ContentPart;
use serde_json::{Value, json};
use std::collections::HashMap;

const SKIP_SIGNATURE_VALIDATION: &str = "skip_thought_signature_validator";

/// Convert one provider-neutral content part into an Antigravity/Gemini wire part.
///
/// Tool calls replayed from historical transcripts may not contain a signature
/// because they originated in another provider. In that case, this emits
/// Gemini's documented validation-bypass sentinel while preserving authentic
/// signatures supplied by Gemini responses.
///
/// # Arguments
/// * `part` — Provider-neutral content part to encode.
/// * `tool_names` — Mapping from prior tool-call IDs to function names used to
///   reconstruct function responses.
///
/// # Returns
/// A JSON wire part, or `None` for unsupported image references that are not
/// data URLs.
///
/// # Examples
/// ```rust
/// use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role};
/// use codetether_provider_gemini_cli::request::build_body;
///
/// let req = CompletionRequest {
///     messages: vec![Message {
///         role: Role::Assistant,
///         content: vec![ContentPart::ToolCall {
///             id: "call-1".into(), name: "batch".into(), arguments: "{}".into(),
///             thought_signature: None,
///         }],
///     }],
///     tools: vec![], model: "gemini-4-neon-medium".into(),
///     temperature: None, top_p: None, max_tokens: None, stop: vec![],
/// };
/// let body = build_body(&req, "prompt-1", Some("aicode-consumers"), Some("session-1"));
/// assert_eq!(body["request"]["contents"][0]["parts"][0]["thoughtSignature"],
///            "skip_thought_signature_validator");
/// ```
pub(crate) fn convert_part(part: &ContentPart, tool_names: &HashMap<&str, &str>) -> Option<Value> {
    match part {
        ContentPart::Text { text } => Some(json!({ "text": text })),
        ContentPart::Thinking { text, signature } => {
            let mut obj = json!({ "text": text, "thought": true });
            if let Some(sig) = signature {
                obj["thoughtSignature"] = json!(sig);
            }
            Some(obj)
        }
        ContentPart::Image { url, mime_type } => parse_data_url_part(url, mime_type.as_deref()),
        ContentPart::ToolCall {
            id: _,
            name,
            arguments,
            thought_signature,
        } => {
            let args: Value = serde_json::from_str(arguments).unwrap_or_else(|_| json!({}));
            let mut obj = json!({
                "functionCall": { "name": name, "args": args }
            });
            obj["thoughtSignature"] = json!(
                thought_signature
                    .as_deref()
                    .filter(|signature| !signature.is_empty())
                    .unwrap_or(SKIP_SIGNATURE_VALIDATION)
            );
            Some(obj)
        }
        ContentPart::ToolResult {
            tool_call_id,
            content,
        } => {
            let name = tool_names
                .get(tool_call_id.as_str())
                .copied()
                .unwrap_or("tool");
            Some(json!({
                "functionResponse": {
                    "name": name,
                    "response": { "output": content }
                }
            }))
        }
        ContentPart::File { path, .. } => Some(json!({ "text": format!("[file: {path}]") })),
    }
}

/// Convert an image data URL into a Gemini `inlineData` part.
///
/// # Arguments
/// * `url` — Image URL; only `data:` URLs are supported.
/// * `mime_hint` — Optional MIME type used when the data URL has no subtype.
///
/// # Returns
/// A JSON `inlineData` part, or `None` when `url` is not a valid data URL.
fn parse_data_url_part(url: &str, mime_hint: Option<&str>) -> Option<Value> {
    let rest = url.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    let mime = meta
        .split(';')
        .next()
        .filter(|s| !s.is_empty())
        .or(mime_hint)
        .unwrap_or("image/png");
    Some(json!({ "inlineData": { "mimeType": mime, "data": data } }))
}
