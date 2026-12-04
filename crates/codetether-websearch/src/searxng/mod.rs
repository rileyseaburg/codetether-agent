//! Self-hosted SearXNG JSON API discovery, request building, and parsing.
mod config;
mod discover;
mod mdns;
mod parse;
mod probe;

pub(crate) use config::missing_url;
pub use config::{
    SEARXNG_AUTODETECT_ENV, SEARXNG_DISCOVERY_URLS_ENV, SEARXNG_URL_ENV, SEARXNG_VAULT_SECRET_PATH,
};
pub(crate) use discover::resolve;
pub use mdns::SEARXNG_MDNS_SERVICE_TYPE;
pub(crate) use parse::{parse, url};
#[cfg(test)]
pub(crate) use {
    config::{autodetect_enabled_from, collect_candidates},
    mdns::{is_searxng_mdns, service_urls},
    probe::{is_searxng_config, probe_first},
};
