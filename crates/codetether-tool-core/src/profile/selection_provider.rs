//! Provider-specific defaults for automatic tool-profile selection.

use super::RequestedProfile;

pub(super) fn resolve_discovery(requested: RequestedProfile, provider: &str) -> bool {
    requested == RequestedProfile::Automatic
        && matches!(
            provider,
            "gemini-web"
                | "openrouter"
                | "lmstudio"
                | "qwen4"
                | "qwen4-local"
                | "qwen4_local"
                | "local-qwen4"
                | "local_qwen4"
        )
}

pub(super) fn prefers_coding(provider: &str) -> bool {
    matches!(provider, "openai-codex" | "codex" | "chatgpt")
}
