//! Backend selection environment variable and fallback ordering.
use crate::{Backend, SearchFailure};

/// Environment variable selecting backends: `auto` (default), `searxng`,
/// `brave`, `brave-llm-context`, `bing`, `duckduckgo`.
pub const BACKEND_ENV: &str = "CODETETHER_WEBSEARCH_BACKEND";

/// Resolve the ordered backend list from a [`BACKEND_ENV`] or parameter value.
///
/// `auto` tries configured API backends first — SearXNG when
/// `searxng_configured` ([`crate::SEARXNG_URL_ENV`]), then Brave Web Search
/// when `brave_configured` ([`crate::BRAVE_API_KEY_ENV`]) — followed by
/// DuckDuckGo and Bing, stopping at the first success. Explicit values never
/// fall back. Every attempt is recorded in the search evidence line.
///
/// # Arguments
/// * `value` - Optional selector (`auto`, `searxng`, `brave`, `brave-llm-context`, `bing`, `duckduckgo`).
/// * `searxng_configured` - Whether [`crate::SEARXNG_URL_ENV`] is configured.
/// * `brave_configured` - Whether a Brave Search API key is configured.
///
/// # Returns
/// Ordered list of [`Backend`] variants to attempt.
///
/// # Errors
/// Returns [`SearchFailure::Config`] for unsupported selector values.
///
/// # Examples
/// ```rust
/// use codetether_websearch::{Backend, backend_order};
/// assert_eq!(
///     backend_order(Some("auto"), true, true).unwrap(),
///     vec![Backend::SearXng, Backend::Brave, Backend::DuckDuckGo, Backend::Bing]
/// );
/// assert_eq!(
///     backend_order(Some("brave"), false, false).unwrap(),
///     vec![Backend::Brave]
/// );
/// ```
pub fn backend_order(
    value: Option<&str>,
    searxng_configured: bool,
    brave_configured: bool,
) -> Result<Vec<Backend>, SearchFailure> {
    let mut auto = Vec::with_capacity(4);
    if searxng_configured {
        auto.push(Backend::SearXng);
    }
    if brave_configured {
        auto.push(Backend::Brave);
    }
    auto.push(Backend::DuckDuckGo);
    auto.push(Backend::Bing);
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "auto") => Ok(auto),
        Some("searxng") => Ok(vec![Backend::SearXng]),
        Some("brave" | "brave-web" | "brave_web") => Ok(vec![Backend::Brave]),
        Some(
            "brave-llm-context" | "brave_llm_context" | "brave-context" | "brave_context"
            | "llm-context" | "llm_context",
        ) => Ok(vec![Backend::BraveLlmContext]),
        Some("bing") => Ok(vec![Backend::Bing]),
        Some("duckduckgo" | "ddg") => Ok(vec![Backend::DuckDuckGo]),
        Some(other) => Err(SearchFailure::Config(format!(
            "{BACKEND_ENV}={other} is not one of auto, searxng, brave, brave-llm-context, bing, duckduckgo"
        ))),
    }
}
