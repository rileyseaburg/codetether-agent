//! Deserialization models for Brave LLM Context API responses.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct ContextResponse {
    pub(super) grounding: Option<Grounding>,
    #[serde(default)]
    pub(super) sources: BTreeMap<String, SourceMeta>,
}

#[derive(Deserialize)]
pub(super) struct Grounding {
    #[serde(default)]
    pub(super) generic: Vec<GenericItem>,
}

#[derive(Deserialize)]
pub(super) struct GenericItem {
    #[serde(default)]
    pub(super) url: String,
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) snippets: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct SourceMeta {
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) snippet: String,
    #[serde(default)]
    pub(super) description: String,
}
