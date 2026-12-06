//! Static default model catalogs for OpenAI-compatible providers.

use codetether_provider_core::ModelInfo;

use super::OpenAIProvider;

impl OpenAIProvider {
    /// Return known models for specific OpenAI-compatible providers.
    pub(super) fn provider_default_models(&self) -> Vec<ModelInfo> {
        let (context_window, max_output_tokens) = if self.is_qwen4() {
            (super::qwen4::QWEN4_DEFAULT_CONTEXT_WINDOW, Some(8_192))
        } else {
            (128_000, Some(16_384))
        };
        default_pairs(&self.provider_name)
            .into_iter()
            .map(|(id, name)| ModelInfo {
                id: id.to_string(),
                name: name.to_string(),
                provider: self.provider_name.clone(),
                context_window,
                max_output_tokens,
                supports_vision: false,
                supports_tools: true,
                supports_streaming: true,
                input_cost_per_million: None,
                output_cost_per_million: None,
            })
            .collect()
    }
}

fn default_pairs(provider_name: &str) -> Vec<(&'static str, &'static str)> {
    if super::qwen4::is_qwen4_provider(provider_name) {
        return vec![(
            super::qwen4::QWEN4_DEFAULT_MODEL,
            "Qwen4 35B A3B (Local llama.cpp)",
        )];
    }
    match provider_name {
        "cerebras" => vec![
            ("gpt-oss-120b", "GPT-OSS 120B"),
            ("gemma-4-31b", "Gemma 4 31B (Preview)"),
            ("zai-glm-4.7", "GLM-4.7 (Z.ai on Cerebras)"),
        ],
        "minimax" => vec![
            ("MiniMax-M2.5", "MiniMax M2.5"),
            ("MiniMax-M2.5-highspeed", "MiniMax M2.5 Highspeed"),
            ("MiniMax-M2.1", "MiniMax M2.1"),
            ("MiniMax-M2.1-highspeed", "MiniMax M2.1 Highspeed"),
            ("MiniMax-M2", "MiniMax M2"),
        ],
        "novita" => vec![
            ("qwen/qwen3.5-35b-a3b", "Qwen 3.5 35B A3B"),
            ("deepseek/deepseek-v3-0324", "DeepSeek V3"),
            ("meta-llama/llama-3.1-70b-instruct", "Llama 3.1 70B"),
            ("meta-llama/llama-3.1-8b-instruct", "Llama 3.1 8B"),
        ],
        _ => vec![],
    }
}
