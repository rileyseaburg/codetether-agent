//! Convert Gemini `usageMetadata` into provider-neutral `Usage`.
use super::wire::UsageMetadata;
use codetether_provider_core::Usage;

pub(crate) fn convert(meta: Option<&UsageMetadata>) -> Usage {
    let Some(m) = meta else {
        return Usage::default();
    };
    let total = if m.total_token_count > 0 {
        m.total_token_count
    } else {
        m.prompt_token_count
            .saturating_add(m.candidates_token_count)
    };
    Usage {
        prompt_tokens: m.prompt_token_count,
        completion_tokens: m.candidates_token_count,
        total_tokens: total,
        cache_read_tokens: m.cached_content_token_count,
        cache_write_tokens: None,
    }
}
