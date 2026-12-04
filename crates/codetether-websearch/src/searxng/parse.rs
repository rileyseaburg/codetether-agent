//! SearXNG JSON search URL builder and response parser.
use crate::{SearchFailure, result::SearchResult, text::strip_tags};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    results: Vec<Item>,
    #[serde(default)]
    unresponsive_engines: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    content: String,
}

/// JSON search URL for `query` against the instance at `base`.
pub(crate) fn url(base: &str, query: &str) -> String {
    format!(
        "{}/search?q={}&format=json&language=en-US",
        base.trim_end_matches('/'),
        urlencoding::encode(query)
    )
}

/// Empty results with every engine unresponsive is an upstream outage, not
/// "no results".
pub(crate) fn parse(
    status: u16,
    body: &str,
    max: usize,
) -> Result<Vec<SearchResult>, SearchFailure> {
    if let Some(failure) = SearchFailure::from_status(status) {
        return Err(failure);
    }
    let page: Response = serde_json::from_str(body)
        .map_err(|e| SearchFailure::Malformed(format!("SearXNG JSON: {e}")))?;
    if page.results.is_empty() && !page.unresponsive_engines.is_empty() {
        return Err(SearchFailure::Upstream(format!(
            "SearXNG engines unresponsive: {}",
            serde_json::Value::from(page.unresponsive_engines)
        )));
    }
    let items = page
        .results
        .into_iter()
        .filter(|i| i.url.starts_with("http"));
    let results = items.take(max).map(|i| SearchResult {
        title: strip_tags(&i.title),
        url: i.url,
        snippet: strip_tags(&i.content),
    });
    Ok(results.collect())
}
