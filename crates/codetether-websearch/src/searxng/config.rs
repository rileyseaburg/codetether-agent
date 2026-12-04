//! Environment settings and candidate URLs for SearXNG auto-detection.
use crate::SearchFailure;

/// Environment variable holding an explicit SearXNG base URL.
pub const SEARXNG_URL_ENV: &str = "CODETETHER_SEARXNG_URL";

/// Set to `0` or `false` to disable local-network SearXNG auto-detection.
pub const SEARXNG_AUTODETECT_ENV: &str = "CODETETHER_SEARXNG_AUTODETECT";

/// Optional comma-separated candidate SearXNG URLs to probe on the LAN.
pub const SEARXNG_DISCOVERY_URLS_ENV: &str = "CODETETHER_SEARXNG_DISCOVERY_URLS";

/// Vault KV path for storing a shared SearXNG URL (`secret/codetether/searxng`).
pub const SEARXNG_VAULT_SECRET_PATH: &str = "codetether/searxng";

const IN_CLUSTER_URL: &str = "http://searxng.searxng.svc.cluster.local:8080";
const LAN_CANDIDATES: [&str; 6] = [
    "http://127.0.0.1:8080",
    "http://127.0.0.1:8888",
    "http://searxng.local:8080",
    "http://searxng.local",
    "http://searxng:8080",
    "http://searxng",
];

pub(crate) fn configured() -> Option<String> {
    env_non_empty(SEARXNG_URL_ENV)
}

pub(crate) fn autodetect_enabled() -> bool {
    let val = std::env::var(SEARXNG_AUTODETECT_ENV).ok();
    autodetect_enabled_from(val.as_deref())
}

pub(crate) fn autodetect_enabled_from(value: Option<&str>) -> bool {
    !matches!(
        value.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        Some("0" | "false" | "no" | "off")
    )
}

pub(crate) fn static_candidates() -> Vec<String> {
    let extra = std::env::var(SEARXNG_DISCOVERY_URLS_ENV).ok();
    let in_cluster = env_non_empty("KUBERNETES_SERVICE_HOST").is_some();
    collect_candidates(extra.as_deref(), in_cluster)
}

pub(crate) fn collect_candidates(extra_csv: Option<&str>, in_cluster: bool) -> Vec<String> {
    let mut urls = Vec::new();
    if let Some(csv) = extra_csv {
        for raw in csv.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            push_unique(&mut urls, raw);
        }
    }
    if in_cluster {
        push_unique(&mut urls, IN_CLUSTER_URL);
    }
    for candidate in LAN_CANDIDATES {
        push_unique(&mut urls, candidate);
    }
    urls
}

pub(crate) fn missing_url() -> SearchFailure {
    SearchFailure::Config(format!(
        "{SEARXNG_URL_ENV} is not set and no SearXNG instance was auto-detected on the local network"
    ))
}

pub(super) fn push_unique(list: &mut Vec<String>, raw: &str) {
    let normalized = raw.trim().trim_end_matches('/');
    if !normalized.is_empty() && !list.iter().any(|item| item == normalized) {
        list.push(normalized.to_string());
    }
}

fn env_non_empty(name: &str) -> Option<String> {
    let value = std::env::var(name).ok()?;
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}
