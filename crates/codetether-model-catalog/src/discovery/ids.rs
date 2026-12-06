//! Model identifier helpers.

pub fn canonical_provider(provider: &str) -> &str {
    match provider {
        "zhipuai" => "zai",
        "unsloth-studio" | "remote-llm" | "remote_llm" => "unsloth",
        "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4" => "qwen4",
        other => other,
    }
}

pub fn model_id(provider: &str, model_id: &str) -> String {
    let canonical = canonical_provider(provider);
    let trimmed = model_id.trim_start_matches('/');
    // Upstream Unsloth Studio model IDs frequently use the `unsloth/` HF org
    // prefix (e.g. `unsloth/Qwen4-35B-A3B-GGUF`); keep it intact after the
    // provider prefix so routing sends the full repo ID upstream.
    if canonical == "unsloth" {
        return format!("{canonical}/{trimmed}");
    }
    if trimmed.starts_with(&format!("{canonical}/")) {
        trimmed.to_string()
    } else if provider != canonical && trimmed.starts_with(&format!("{provider}/")) {
        format!("{canonical}/{}", &trimmed[provider.len() + 1..])
    } else {
        format!("{canonical}/{trimmed}")
    }
}

#[cfg(test)]
mod tests {
    use super::{canonical_provider, model_id};

    #[test]
    fn preserves_unsloth_org_prefix_in_catalog_model_ids() {
        assert_eq!(canonical_provider("remote-llm"), "unsloth");
        assert_eq!(
            model_id("unsloth", "unsloth/Qwen4-35B-A3B-GGUF"),
            "unsloth/unsloth/Qwen4-35B-A3B-GGUF"
        );
        assert_eq!(
            model_id("remote-llm", "unsloth/Qwen4-35B-A3B-GGUF"),
            "unsloth/unsloth/Qwen4-35B-A3B-GGUF"
        );
        assert_eq!(canonical_provider("qwen4-local"), "qwen4");
        assert_eq!(model_id("qwen4-local", "qwen4-35b"), "qwen4/qwen4-35b");
    }
}

pub fn display_name(provider: &str, name: &str) -> String {
    let provider = canonical_provider(provider);
    format!("{}: {name}", provider.to_uppercase())
}
