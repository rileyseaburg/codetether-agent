//! Native web search as an executable tool.
//!
//! [WebSearchTool] queries configured or auto-detected API backends first —
//! self-hosted SearXNG JSON API ([`SEARXNG_URL_ENV`], Vault, or local-network
//! mDNS/LAN auto-detection) and Brave Search API (HashiCorp Vault
//! [`BRAVE_VAULT_SECRET_PATH`] / [`BRAVE_VAULT_PROVIDER_ID`] or
//! [`BRAVE_API_KEY_ENV`] / [`CODETETHER_BRAVE_API_KEY_ENV`]) — then
//! DuckDuckGo HTML, then Bing HTML, stopping at the first success (override
//! with [`BACKEND_ENV`] or the `backend` parameter, including
//! `brave-llm-context` for Brave's pre-extracted LLM Context endpoint). Output
//! keeps the historical `N. title` / `   URL: ...` / snippet lines and appends
//! one [`EVIDENCE_PREFIX`] JSON line recorded from the actual HTTP exchange:
//! query, backend, status, request ID, source URLs, and every attempt.
//!
//! Provider failures (challenge pages, rate limits, HTTP errors, transport
//! errors, unparseable pages) return an unsuccessful result carrying a
//! [`SearchFailure`] code. They are never reported as "No results found",
//! which is reserved for a provider page that legitimately lists nothing.
use anyhow::{Context, Result};
use async_trait::async_trait;
use codetether_tool_core::{Tool, ToolResult};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
mod attempt;
mod backend;
mod backend_order;
mod bing;
mod brave;
mod construct;
mod duckduckgo;
mod execute;
mod failure;
mod fallback;
mod page;
mod params;
mod quality;
mod report;
mod request_spec;
mod result;
mod schema;
mod searxng;
mod text;
mod tool;
pub use backend::Backend;
pub use backend_order::{BACKEND_ENV, backend_order};
pub use brave::{
    BRAVE_API_KEY_ENV, BRAVE_API_URL_ENV, BRAVE_SEARCH_API_KEY_ENV, BRAVE_VAULT_PROVIDER_ID,
    BRAVE_VAULT_SECRET_PATH, CODETETHER_BRAVE_API_KEY_ENV,
};
pub use construct::WebSearchTool;
pub use failure::SearchFailure;
use params::Params;
pub use report::EVIDENCE_PREFIX;
pub use searxng::{
    SEARXNG_AUTODETECT_ENV, SEARXNG_DISCOVERY_URLS_ENV, SEARXNG_MDNS_SERVICE_TYPE, SEARXNG_URL_ENV,
    SEARXNG_VAULT_SECRET_PATH,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
#[cfg(test)]
mod brave_tests;
#[cfg(test)]
mod fallback_tests;
#[cfg(test)]
mod quality_tests;

#[cfg(test)]
mod quality_partial_tests;
#[cfg(test)]
mod searxng_discover_tests;
#[cfg(test)]
mod tests;
