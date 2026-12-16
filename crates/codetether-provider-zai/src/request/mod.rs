//! Buffered completion payload assembly with explicit field conventions.
//!
//! [encode_buffered] accepts already-converted history and thinking settings.
//! [BufferedFormat] keeps application and injected-client field behavior distinct.
use crate::CompletionRequest;
use serde_json::Value;
mod controls;
mod encode;
mod format;
mod tools;
pub use encode::encode_buffered;
pub use format::BufferedFormat;
pub(crate) use tools::tools;
#[cfg(test)]
mod tests;

/// Report the encoded settings without logging prompts, reasoning, or tool inputs.
pub(crate) fn log_settings(body: &Value) {
    tracing::info!(
        model = body["model"].as_str(),
        max_tokens = body["max_tokens"].as_u64(),
        thinking = body["thinking"]["type"].as_str(),
        streaming = body["stream"].as_bool().unwrap_or(false),
        "Z.AI generation settings"
    );
}

pub(crate) fn body(request: &CompletionRequest) -> Value {
    let include_reasoning = crate::thinking::should_preserve_reasoning_for_request(request);
    encode_buffered(
        request,
        crate::messages::convert(&request.messages, include_reasoning),
        tools(request),
        crate::thinking::thinking_config_for_request(request),
        BufferedFormat::ExplicitControls,
    )
}
