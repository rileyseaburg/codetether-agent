//! Map Brave LLM Context items and source metadata into [`SearchResult`].
use super::llm_context_types::{GenericItem, SourceMeta};
use crate::{result::SearchResult, text::strip_tags};
use std::collections::BTreeMap;

pub(super) fn into_result(
    item: GenericItem,
    sources: &BTreeMap<String, SourceMeta>,
) -> SearchResult {
    let meta = sources.get(&item.url);
    let title = pick([
        strip_tags(&item.title),
        meta.map(|m| strip_tags(&m.title)).unwrap_or_default(),
    ]);
    let joined = item
        .snippets
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let snippet = pick([
        joined,
        meta.map(|m| m.snippet.trim().to_string())
            .unwrap_or_default(),
        meta.map(|m| m.description.trim().to_string())
            .unwrap_or_default(),
    ]);
    SearchResult {
        title,
        url: item.url,
        snippet,
    }
}

fn pick<const N: usize>(candidates: [String; N]) -> String {
    candidates
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}
