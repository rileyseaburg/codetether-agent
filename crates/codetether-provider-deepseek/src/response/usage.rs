//! Total prompt tokens include cache hits, which DeepSeek also reports separately.
use codetether_provider_core::Usage;
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct DsUsage {
    prompt_tokens: usize,
    completion_tokens: usize,
    total_tokens: usize,
    prompt_cache_hit_tokens: Option<usize>,
    prompt_cache_miss_tokens: Option<usize>,
}

impl From<DsUsage> for Usage {
    fn from(value: DsUsage) -> Self {
        Self {
            prompt_tokens: value.prompt_tokens,
            completion_tokens: value.completion_tokens,
            total_tokens: value.total_tokens,
            cache_read_tokens: value.prompt_cache_hit_tokens,
            cache_write_tokens: value.prompt_cache_miss_tokens,
        }
    }
}
