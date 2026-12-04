//! Brave LLM Context API (`/res/v1/llm/context`) request and response parsing.
use super::{
    config::BraveCredentials, llm_context_map::into_result, llm_context_types::ContextResponse,
};
use crate::{SearchFailure, request_spec::RequestSpec, result::SearchResult};

/// Build the Brave LLM Context URL for `query` and `max` sources.
pub(crate) fn url(base: &str, query: &str, max: usize) -> String {
    let count = max.clamp(1, 50);
    format!(
        "{}/res/v1/llm/context?q={}&count={count}&maximum_number_of_urls={count}",
        base.trim_end_matches('/'),
        urlencoding::encode(query),
    )
}

/// Construct an authenticated Brave LLM Context request.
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

/// Parse a Brave LLM Context JSON response into pre-extracted grounding results.
pub(crate) fn parse(
    status: u16,
    body: &str,
    max: usize,
) -> Result<Vec<SearchResult>, SearchFailure> {
    if let Some(failure) = SearchFailure::from_status(status) {
        return Err(failure);
    }
    let page: ContextResponse = serde_json::from_str(body)
        .map_err(|e| SearchFailure::Malformed(format!("Brave LLM Context JSON: {e}")))?;
    let Some(grounding) = page.grounding else {
        return Err(SearchFailure::Malformed(
            "Brave LLM Context response missing grounding section".into(),
        ));
    };
    let sources = &page.sources;
    Ok(grounding
        .generic
        .into_iter()
        .filter(|item| item.url.starts_with("http"))
        .take(max)
        .map(|item| into_result(item, sources))
        .collect())
}
