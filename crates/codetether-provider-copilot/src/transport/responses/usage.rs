//! Copilot Responses usage decoding.

use codetether_provider_core::Usage;
use serde_json::Value;

pub(super) fn decode(value: Option<&Value>) -> Usage {
    let number = |key: &str| value.and_then(|v| v.get(key)).and_then(Value::as_u64).unwrap_or(0) as usize;
    let detail = |key: &str| value
        .and_then(|v| v.get("input_tokens_details"))
        .and_then(|v| v.get(key))
        .and_then(Value::as_u64)
        .map(|v| v as usize);
    Usage {
        prompt_tokens: number("input_tokens"),
        completion_tokens: number("output_tokens"),
        total_tokens: number("total_tokens"),
        cache_read_tokens: detail("cached_tokens"),
        cache_write_tokens: detail("cache_write_tokens"),
    }
}
