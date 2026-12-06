use super::{parse_model_string, resolve_model};
use crate::{CompletionRequest, CompletionResponse, ModelInfo, Provider, StreamChunk};
use anyhow::Result;
use async_trait::async_trait;
use std::{collections::HashMap, sync::Arc};

struct DummyProvider(&'static str);

#[async_trait]
impl Provider for DummyProvider {
    fn name(&self) -> &str {
        self.0
    }
    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(Vec::new())
    }
    async fn complete(&self, _request: CompletionRequest) -> Result<CompletionResponse> {
        anyhow::bail!("unused")
    }
    async fn complete_stream(
        &self,
        _request: CompletionRequest,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>> {
        anyhow::bail!("unused")
    }
}

#[test]
fn parses_provider_model() {
    assert_eq!(
        parse_model_string("openai/gpt-4o"),
        (Some("openai"), "gpt-4o")
    );
}

#[test]
fn parses_bare_model() {
    assert_eq!(parse_model_string("gpt-4o"), (None, "gpt-4o"));
}

#[test]
fn parses_nested_provider() {
    assert_eq!(
        parse_model_string("openrouter/openai/gpt-5-codex"),
        (Some("openrouter"), "openai/gpt-5-codex")
    );
}

#[test]
fn resolves_unsloth_aliases_and_preserves_nested_model_ids() {
    let mut providers: HashMap<String, Arc<dyn Provider>> = HashMap::new();
    providers.insert("unsloth".into(), Arc::new(DummyProvider("unsloth")));

    for spec in [
        "unsloth/unsloth/gemma-4-26b",
        "unsloth-studio/unsloth/gemma-4-26b",
        "remote-llm/unsloth/gemma-4-26b",
        "remote_llm/unsloth/gemma-4-26b",
    ] {
        let (provider, model) = resolve_model(&providers, spec).unwrap();
        assert_eq!(provider.name(), "unsloth");
        assert_eq!(model, "unsloth/gemma-4-26b");
    }
}

#[test]
fn resolves_qwen4_aliases() {
    let mut providers: HashMap<String, Arc<dyn Provider>> = HashMap::new();
    providers.insert("qwen4".into(), Arc::new(DummyProvider("qwen4")));

    for spec in [
        "qwen4/qwen4-35b",
        "qwen4-local/qwen4-35b",
        "qwen4_local/qwen4-35b",
        "local-qwen4/qwen4-35b",
        "local_qwen4/qwen4-35b",
    ] {
        let (provider, model) = resolve_model(&providers, spec).unwrap();
        assert_eq!(provider.name(), "qwen4");
        assert_eq!(model, "qwen4-35b");
    }
}
