//! Local Qwen4 (`llama-server`) OpenAI-compatible provider helpers.
//!
//! Targets the local `llama.cpp` server configured by `ask-qwen4.sh` /
//! `run-qwen4.sh` (default `http://127.0.0.1:58090`, model alias `qwen4-35b`,
//! 32k context window, no bearer key required). Normalizes endpoint URLs,
//! extracts live `meta.n_ctx` from `/v1/models`, enables raw-SSE reasoning +
//! tool streaming, and honors `QWEN4_TIMEOUT` and `QWEN4_THINKING`.

use std::time::Duration;

use anyhow::{Result, ensure};
use codetether_provider_core::{CompletionRequest, ModelInfo};
use serde_json::{Value, json};

use super::OpenAIProvider;
use super::parse_models::value_to_usize;

/// Canonical provider identifier for the local Qwen4 `llama-server` endpoint.
pub const QWEN4_PROVIDER_NAME: &str = "qwen4";

/// Default local OpenAI-compatible API root served by `run-qwen4.sh`.
pub const QWEN4_DEFAULT_BASE_URL: &str = "http://127.0.0.1:58090/v1";

/// Default `llama-server` `--alias` for the local Qwen4-35B-A3B server.
pub const QWEN4_DEFAULT_MODEL: &str = "qwen4-35b";

/// Default loaded context window (`-c 32768`) when `/v1/models` omits `meta.n_ctx`.
pub const QWEN4_DEFAULT_CONTEXT_WINDOW: usize = 32_768;

/// Default per-request HTTP timeout in seconds (matches `ask-qwen4.sh`).
const QWEN4_DEFAULT_TIMEOUT_SECS: u64 = 600;

/// Return `true` when `name` refers to the local Qwen4 provider or an alias.
///
/// # Arguments
/// * `name` — Provider identifier or configured alias.
///
/// # Returns
/// `true` for `"qwen4"`, `"qwen4-local"`, `"qwen4_local"`, `"local-qwen4"`,
/// and `"local_qwen4"`.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::is_qwen4_provider;
///
/// assert!(is_qwen4_provider("qwen4"));
/// assert!(is_qwen4_provider("qwen4-local"));
/// assert!(is_qwen4_provider("local-qwen4"));
/// assert!(!is_qwen4_provider("openai"));
/// ```
pub fn is_qwen4_provider(name: &str) -> bool {
    matches!(
        name,
        "qwen4" | "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4"
    )
}

/// Normalize a local Qwen4 `llama-server` URL to its OpenAI-compatible `/v1` root.
///
/// Accepts a bare server root (`http://127.0.0.1:58090`), a `/v1` root, or a
/// pasted leaf endpoint such as `/health`, `/api/health`, `/v1/models`,
/// `/v1/chat/completions`, or `/v1/embeddings`, returning `.../v1` with no
/// trailing slash.
///
/// # Arguments
/// * `base_url` — Configured Qwen4 server URL.
///
/// # Returns
/// The normalized OpenAI-compatible `/v1` API base URL.
///
/// # Errors
/// Returns an error if `base_url` is empty, does not start with `http://` or
/// `https://`, or has no host component.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::normalize_qwen4_base_url;
///
/// assert_eq!(
///     normalize_qwen4_base_url("http://127.0.0.1:58090").unwrap(),
///     "http://127.0.0.1:58090/v1"
/// );
/// assert_eq!(
///     normalize_qwen4_base_url("http://127.0.0.1:58090/health").unwrap(),
///     "http://127.0.0.1:58090/v1"
/// );
/// assert_eq!(
///     normalize_qwen4_base_url("http://127.0.0.1:58090/v1/chat/completions").unwrap(),
///     "http://127.0.0.1:58090/v1"
/// );
/// assert!(normalize_qwen4_base_url("   ").is_err());
/// ```
pub fn normalize_qwen4_base_url(base_url: &str) -> Result<String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    ensure!(
        !trimmed.is_empty(),
        "Qwen4 requires a nonempty base_url (e.g. http://127.0.0.1:58090)"
    );
    let rest = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"));
    ensure!(
        rest.is_some_and(|after| !after.is_empty() && !after.starts_with('/')),
        "Qwen4 base_url must start with http:// or https:// and include a host"
    );

    let stripped = trimmed
        .strip_suffix("/chat/completions")
        .or_else(|| trimmed.strip_suffix("/models"))
        .or_else(|| trimmed.strip_suffix("/embeddings"))
        .or_else(|| trimmed.strip_suffix("/api/health"))
        .or_else(|| trimmed.strip_suffix("/health"))
        .unwrap_or(trimmed)
        .trim_end_matches('/');

    if stripped.ends_with("/v1") {
        Ok(stripped.to_string())
    } else {
        Ok(format!("{stripped}/v1"))
    }
}

/// Derive the `llama-server` `/health` URL from a normalized Qwen4 API base URL.
///
/// # Arguments
/// * `api_base` — Normalized OpenAI-compatible base URL (typically ending in `/v1`).
///
/// # Returns
/// The corresponding `<root>/health` endpoint URL.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::qwen4_health_url;
///
/// assert_eq!(
///     qwen4_health_url("http://127.0.0.1:58090/v1"),
///     "http://127.0.0.1:58090/health"
/// );
/// ```
pub fn qwen4_health_url(api_base: &str) -> String {
    let trimmed = api_base.trim().trim_end_matches('/');
    let root = trimmed.strip_suffix("/v1").unwrap_or(trimmed);
    format!("{root}/health")
}

/// Parse a `llama-server` `/v1/models` payload, reading `meta.n_ctx` for exact
/// loaded context capacity instead of the generic 128k fallback.
pub(super) fn parse_models(payload: &Value, provider_name: &str) -> Vec<ModelInfo> {
    payload
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let mut model = OpenAIProvider::model_info_from_api_entry(entry, provider_name)?;
            let explicit_ctx = value_to_usize(
                entry
                    .pointer("/limits/max_context_window_tokens")
                    .or_else(|| entry.get("context_window"))
                    .or_else(|| entry.pointer("/meta/n_ctx"))
                    .or_else(|| entry.get("context_length"))
                    .or_else(|| entry.get("max_model_len"))
                    .or_else(|| entry.get("n_ctx")),
            );
            model.context_window = explicit_ctx.unwrap_or(QWEN4_DEFAULT_CONTEXT_WINDOW);
            Some(model)
        })
        .collect()
}

pub(super) fn thinking_override_from_env() -> Option<bool> {
    ["CODETETHER_QWEN4_THINKING", "QWEN4_THINKING"]
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .and_then(|value| match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        })
}

pub(super) fn streaming_options(body: &mut Value, request: &CompletionRequest) {
    if !request.stop.is_empty() {
        body["stop"] = json!(request.stop);
    }
    if let Some(enable_thinking) = thinking_override_from_env() {
        body["chat_template_kwargs"] = json!({ "enable_thinking": enable_thinking });
    }
}

pub(super) fn request_timeout() -> Duration {
    let secs = ["CODETETHER_QWEN4_TIMEOUT", "QWEN4_TIMEOUT"]
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|&secs| secs > 0)
        .unwrap_or(QWEN4_DEFAULT_TIMEOUT_SECS)
        .clamp(10, 3_600);
    Duration::from_secs(secs)
}

fn default_model_from_env() -> String {
    ["QWEN4_MODEL", "CODETETHER_QWEN4_MODEL"]
        .iter()
        .find_map(|var| {
            std::env::var(var)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| QWEN4_DEFAULT_MODEL.to_string())
}

impl OpenAIProvider {
    pub(super) fn is_qwen4(&self) -> bool {
        is_qwen4_provider(&self.provider_name)
    }

    /// Resolve `"default"`, `"qwen4"`, or an empty model id to the active
    /// `llama-server` model alias reported by `/v1/models` (or `qwen4-35b`).
    pub(super) async fn resolve_qwen4_model(&self, request: &mut CompletionRequest) {
        let requested = request.model.trim();
        if !requested.is_empty() && requested != "default" && requested != QWEN4_PROVIDER_NAME {
            return;
        }
        let models = self.discover_models_from_api().await;
        let resolved = models
            .first()
            .map(|model| model.id.clone())
            .unwrap_or_else(default_model_from_env);
        tracing::debug!(
            provider = %self.provider_name,
            requested = %requested,
            resolved = %resolved,
            "Resolved local Qwen4 model identifier"
        );
        request.model = resolved;
    }
}
