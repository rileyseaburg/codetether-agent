//! Brave Web Search API (`/res/v1/web/search`) request and response parsing.
use super::{config::BraveCredentials, web_types::WebResponse};
use crate::{SearchFailure, request_spec::RequestSpec, result::SearchResult};

/// Build the Brave Web Search URL for `query` and `max` results.
pub(crate) fn url(base: &str, query: &str, max: usize) -> String {
    let count = max.clamp(1, 20);
    format!(
        "{}/res/v1/web/search?q={}&count={count}",
        base.trim_end_matches('/'),
        urlencoding::encode(query),
    )
}

/// Construct an authenticated Brave Web Search request.
pub(crate) fn request(
    query: &str,
    max: usize,
    creds: Option<&BraveCredentials>,
) -> Result<RequestSpec, SearchFailure> {
    let creds = creds.ok_or_else(super::config::missing_credentials)?;
    let target = url(&creds.base_url, query, max);
    Ok(RequestSpec::get(target)
        .with_headers(super::config::headers(creds.api_key.clone()))
        .with_id_header("x-request-id"))
}

/// Parse a Brave Web Search JSON response into ranked results.
pub(crate) fn parse(
    status: u16,
    body: &str,
    max: usize,
) -> Result<Vec<SearchResult>, SearchFailure> {
    if let Some(failure) = SearchFailure::from_status(status) {
        return Err(failure);
    }
    let page: WebResponse = serde_json::from_str(body)
        .map_err(|e| SearchFailure::Malformed(format!("Brave Web JSON: {e}")))?;
    let Some(section) = page.web else {
        return match page.kind == "search" {
            true => Ok(Vec::new()),
            false => Err(SearchFailure::Malformed(
                "Brave Web response missing type=search and web section".into(),
            )),
        };
    };
    Ok(section
        .results
        .into_iter()
        .filter(|item| item.url.starts_with("http"))
        .take(max)
        .map(super::web_types::WebItem::into_result)
        .collect())
}
