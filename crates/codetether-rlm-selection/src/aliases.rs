//! Canonical provider aliases accepted by the binary's CLI handlers.

pub(super) fn normalize_provider_alias(name: &str) -> &str {
    match name {
        "local-cuda" | "localcuda" => "local_cuda",
        "zhipuai" => "zai",
        "unsloth-studio" | "remote-llm" | "remote_llm" => "unsloth",
        "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4" => "qwen4",
        other => other,
    }
}
