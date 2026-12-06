//! Environment fallback registration for remote Unsloth Studio endpoints.

use crate::Registry;
use codetether_provider_openai::UNSLOTH_PROVIDER_NAME;

fn first_nonempty_env(vars: &[&str]) -> Option<String> {
    vars.iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

pub(super) fn register_unsloth(registry: &mut impl Registry) {
    if registry.contains(UNSLOTH_PROVIDER_NAME) {
        return;
    }

    let base_url = first_nonempty_env(&[
        "UNSLOTH_BASE_URL",
        "CODETETHER_UNSLOTH_BASE_URL",
        "REMOTE_LLM_BASE_URL",
    ]);
    let api_key = first_nonempty_env(&[
        "UNSLOTH_API_KEY",
        "CODETETHER_UNSLOTH_API_KEY",
        "REMOTE_LLM_API_KEY",
    ]);

    match (api_key, base_url) {
        (None, None) => {}
        (Some(_), None) => {
            tracing::warn!(
                provider = UNSLOTH_PROVIDER_NAME,
                "UNSLOTH_API_KEY is set without UNSLOTH_BASE_URL; skipping env registration"
            );
        }
        (None, Some(_)) => {
            tracing::warn!(
                provider = UNSLOTH_PROVIDER_NAME,
                "UNSLOTH_BASE_URL is set without UNSLOTH_API_KEY; skipping env registration"
            );
        }
        (Some(key), Some(url)) => match crate::unsloth::provider(&key, Some(&url)) {
            Ok(provider) => {
                tracing::info!(
                    provider = UNSLOTH_PROVIDER_NAME,
                    "Registered unsloth from environment"
                );
                registry.register(provider);
            }
            Err(error) => {
                tracing::warn!(
                    provider = UNSLOTH_PROVIDER_NAME,
                    %error,
                    "Failed to init unsloth from environment"
                );
            }
        },
    }
}
