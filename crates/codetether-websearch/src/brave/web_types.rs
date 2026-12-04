//! Deserialization models for Brave Web Search API responses.
use crate::{result::SearchResult, text::strip_tags};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct WebResponse {
    #[serde(rename = "type", default)]
    pub(super) kind: String,
    pub(super) web: Option<WebSection>,
}

#[derive(Deserialize)]
pub(super) struct WebSection {
    #[serde(default)]
    pub(super) results: Vec<WebItem>,
}

#[derive(Deserialize)]
pub(super) struct WebItem {
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) url: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) extra_snippets: Vec<String>,
}

impl WebItem {
    pub(super) fn into_result(self) -> SearchResult {
        let desc = strip_tags(&self.description);
        let snippet = if !desc.is_empty() {
            desc
        } else {
            self.extra_snippets
                .iter()
                .map(|s| strip_tags(s))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        };
        SearchResult {
            title: strip_tags(&self.title),
            url: self.url,
            snippet,
        }
    }
}
