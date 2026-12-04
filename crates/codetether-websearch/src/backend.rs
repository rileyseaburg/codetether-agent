//! Search backend identity and request/parser routing.
use crate::{
    SearchFailure, bing, brave, duckduckgo, request_spec::RequestSpec, result::SearchResult,
    searxng,
};

/// Resolved backend credentials passed into one request build.
pub(crate) struct BackendContext<'a> {
    pub(crate) searxng_url: Option<&'a str>,
    pub(crate) brave: Option<&'a brave::BraveCredentials>,
}

/// A concrete web-search provider contacted by [`crate::WebSearchTool`].
///
/// # Examples
/// ```rust
/// use codetether_websearch::{Backend, backend_order};
/// assert_eq!(
///     backend_order(None, false, false).unwrap(),
///     vec![Backend::DuckDuckGo, Backend::Bing]
/// );
/// assert_eq!(backend_order(None, true, false).unwrap()[0], Backend::SearXng);
/// assert_eq!(backend_order(None, false, true).unwrap()[0], Backend::Brave);
/// assert_eq!(
///     backend_order(Some("brave-llm-context"), false, true).unwrap(),
///     vec![Backend::BraveLlmContext]
/// );
/// assert!(backend_order(Some("altavista"), false, false).is_err());
/// match Backend::Brave {
///     Backend::Brave => assert_eq!(Backend::Brave.id(), "brave"),
///     Backend::BraveLlmContext
///     | Backend::Bing
///     | Backend::DuckDuckGo
///     | Backend::SearXng => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Self-hosted SearXNG JSON API (configured via [`crate::SEARXNG_URL_ENV`] or auto-detected).
    SearXng,
    /// Brave Search API Web Search (`/res/v1/web/search`) via Vault or [`crate::BRAVE_API_KEY_ENV`].
    Brave,
    /// Brave Search API LLM Context (`/res/v1/llm/context`) for pre-extracted agent grounding.
    BraveLlmContext,
    /// Bing HTML results (`www.bing.com/search`).
    Bing,
    /// DuckDuckGo HTML results (`html.duckduckgo.com/html`).
    DuckDuckGo,
}

impl Backend {
    /// Stable backend identifier recorded in search evidence.
    pub fn id(self) -> &'static str {
        match self {
            Self::SearXng => "searxng",
            Self::Brave => "brave",
            Self::BraveLlmContext => "brave_llm_context",
            Self::Bing => "bing",
            Self::DuckDuckGo => "duckduckgo",
        }
    }

    /// Build the HTTP request specification for `query` and `max` results.
    pub(crate) fn request(
        self,
        query: &str,
        max: usize,
        ctx: &BackendContext<'_>,
    ) -> Result<RequestSpec, SearchFailure> {
        match self {
            Self::SearXng => {
                let base = ctx.searxng_url.ok_or_else(searxng::missing_url)?;
                Ok(RequestSpec::get(searxng::url(base, query)))
            }
            Self::Brave => brave::request_web(query, max, ctx.brave),
            Self::BraveLlmContext => brave::request_llm_context(query, max, ctx.brave),
            Self::Bing => Ok(RequestSpec::get(bing::url(query)).with_id_header("x-eventid")),
            Self::DuckDuckGo => Ok(RequestSpec::get(duckduckgo::url(query))),
        }
    }

    /// Parse a provider response into results or a typed failure.
    pub(crate) fn parse(
        self,
        status: u16,
        body: &str,
        max: usize,
    ) -> Result<Vec<SearchResult>, SearchFailure> {
        match self {
            Self::SearXng => searxng::parse(status, body, max),
            Self::Brave => brave::parse_web(status, body, max),
            Self::BraveLlmContext => brave::parse_llm_context(status, body, max),
            Self::Bing => bing::parse(status, body, max),
            Self::DuckDuckGo => duckduckgo::parse(status, body, max),
        }
    }
}
