//! Standard and Groq usage metadata carried by streaming completion frames.
use codetether_provider_core::Usage;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct SseUsage {
    #[serde(default)]
    pub(super) prompt_tokens: usize,
    #[serde(default)]
    pub(super) completion_tokens: usize,
    #[serde(default)]
    pub(super) total_tokens: usize,
    #[serde(default)]
    pub(super) prompt_tokens_details: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub(super) struct GroqMetadata {
    #[serde(default)]
    pub(super) usage: Option<SseUsage>,
}

/// Convert a usage frame to the internal [`Usage`] type.
pub(super) fn to_usage(u: &SseUsage) -> Usage {
    Usage {
        prompt_tokens: u.prompt_tokens,
        completion_tokens: u.completion_tokens,
        total_tokens: u.total_tokens,
        cache_read_tokens: u
            .prompt_tokens_details
            .as_ref()
            .and_then(|details| details.get("cached_tokens"))
            .and_then(serde_json::Value::as_u64)
            .and_then(|count| usize::try_from(count).ok())
            .filter(|count| *count <= u.prompt_tokens),
        cache_write_tokens: None,
    }
}

#[test]
fn cached_token_counts_are_optional_and_bounded() {
    for (cached, expected) in [(94, Some(94)), (112, None)] {
        let usage = serde_json::from_value(serde_json::json!({
            "prompt_tokens":111, "prompt_tokens_details":{"cached_tokens": cached}
        }))
        .unwrap();
        let usage = to_usage(&usage);
        assert_eq!(usage.prompt_tokens, 111);
        assert_eq!(usage.cache_read_tokens, expected);
    }
}
