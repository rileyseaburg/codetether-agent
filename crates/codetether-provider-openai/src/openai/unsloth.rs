//! Unsloth Studio OpenAI-compatible remote LLM helpers.
//!
//! Normalizes endpoint URLs (accepting server roots, `/api/health`, `/v1`, or
//! `/v1/chat/completions`), prioritizes loaded models from `/v1/models`, and
//! configures streaming/completion options for remote Unsloth Studio backends.

use anyhow::{Result, ensure};
use codetether_provider_core::{CompletionRequest, ModelInfo};
use serde_json::{Value, json};

use super::OpenAIProvider;
use super::parse_models::value_to_usize;

/// Canonical provider identifier for remote Unsloth Studio endpoints.
pub const UNSLOTH_PROVIDER_NAME: &str = "unsloth";

/// Return `true` when `name` refers to the Unsloth Studio provider or an alias.
///
/// # Arguments
/// * `name` — Provider identifier or configured alias.
///
/// # Returns
/// `true` for `"unsloth"`, `"unsloth-studio"`, `"remote-llm"`, and `"remote_llm"`.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::is_unsloth_provider;
///
/// assert!(is_unsloth_provider("unsloth"));
/// assert!(is_unsloth_provider("remote-llm"));
/// assert!(!is_unsloth_provider("openai"));
/// ```
pub fn is_unsloth_provider(name: &str) -> bool {
    matches!(
        name,
        "unsloth" | "unsloth-studio" | "remote-llm" | "remote_llm"
    )
}

/// Normalize an Unsloth Studio base URL to its OpenAI-compatible `/v1` root.
///
/// Accepts a bare server root (`https://host`), a `/v1` root, or a pasted leaf
/// endpoint such as `/api/health`, `/v1/chat/completions`, `/v1/models`, or
/// `/v1/embeddings`, and returns a normalized `.../v1` URL without a trailing
/// slash.
///
/// # Arguments
/// * `base_url` — Configured Unsloth Studio URL.
///
/// # Returns
/// The normalized OpenAI-compatible `/v1` API base URL.
///
/// # Errors
/// Returns an error if `base_url` is empty, does not use `http://` or
/// `https://`, or has no host component.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::normalize_unsloth_base_url;
///
/// assert_eq!(
///     normalize_unsloth_base_url("https://studio.example.ts.net").unwrap(),
///     "https://studio.example.ts.net/v1"
/// );
/// assert_eq!(
///     normalize_unsloth_base_url("https://studio.example.ts.net/v1/chat/completions").unwrap(),
///     "https://studio.example.ts.net/v1"
/// );
/// assert_eq!(
///     normalize_unsloth_base_url("https://studio.example.ts.net/api/health").unwrap(),
///     "https://studio.example.ts.net/v1"
/// );
/// assert!(normalize_unsloth_base_url("   ").is_err());
/// ```
pub fn normalize_unsloth_base_url(base_url: &str) -> Result<String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    ensure!(
        !trimmed.is_empty(),
        "Unsloth requires a nonempty base_url (e.g. https://<host>/v1)"
    );
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"));
    ensure!(
        rest.is_some_and(|after| !after.is_empty() && !after.starts_with('/')),
        "Unsloth base_url must start with http:// or https:// and include a host"
    );

    let stripped = trimmed
        .strip_suffix("/chat/completions")
        .or_else(|| trimmed.strip_suffix("/models"))
        .or_else(|| trimmed.strip_suffix("/embeddings"))
        .or_else(|| trimmed.strip_suffix("/api/health"))
        .unwrap_or(trimmed)
        .trim_end_matches('/');

    if stripped.ends_with("/v1") {
        Ok(stripped.to_string())
    } else {
        Ok(format!("{stripped}/v1"))
    }
}

/// Derive the Unsloth Studio `/api/health` URL from a normalized API base URL.
///
/// # Arguments
/// * `api_base` — Normalized OpenAI-compatible base URL (typically ending in `/v1`).
///
/// # Returns
/// The corresponding `<root>/api/health` endpoint URL.
///
/// # Examples
/// ```rust
/// use codetether_provider_openai::unsloth_health_url;
///
/// assert_eq!(
///     unsloth_health_url("https://studio.example.ts.net/v1"),
///     "https://studio.example.ts.net/api/health"
/// );
/// ```
pub fn unsloth_health_url(api_base: &str) -> String {
    let trimmed = api_base.trim().trim_end_matches('/');
    let root = trimmed.strip_suffix("/v1").unwrap_or(trimmed);
    format!("{root}/api/health")
}

pub(super) fn parse_models(payload: &Value, provider_name: &str) -> Vec<ModelInfo> {
    let mut loaded = Vec::new();
    let mut unloaded = Vec::new();

    for entry in payload
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(mut model) = OpenAIProvider::model_info_from_api_entry(entry, provider_name)
        else {
            continue;
        };
        if entry.pointer("/limits/max_context_window_tokens").is_none()
            && entry.get("context_window").is_none()
            && let Some(ctx) = value_to_usize(
                entry
                    .get("context_length")
                    .or_else(|| entry.get("max_model_len"))
                    .or_else(|| entry.get("n_ctx")),
            )
        {
            model.context_window = ctx;
        }
        if entry.get("loaded").and_then(Value::as_bool) == Some(true) {
            loaded.push(model);
        } else {
            unloaded.push(model);
        }
    }

    loaded.extend(unloaded);
    loaded
}

pub(super) fn streaming_options(body: &mut Value, request: &CompletionRequest) {
    if !request.stop.is_empty() {
        body["stop"] = json!(request.stop);
    }
}

impl OpenAIProvider {
    pub(super) fn is_unsloth(&self) -> bool {
        is_unsloth_provider(&self.provider_name)
    }

    /// Resolve a bare Unsloth model suffix (such as `Qwen4-35B-A3B-GGUF` from
    /// shorthand or a legacy session) to the full upstream ID reported by
    /// `/v1/models` (such as `unsloth/Qwen4-35B-A3B-GGUF`), preferring loaded
    /// models first.
    pub(super) async fn resolve_unsloth_model(&self, request: &mut CompletionRequest) {
        let requested = request.model.trim();
        if requested.is_empty() || requested == "default" || requested.contains('/') {
            return;
        }
        let models = self.discover_models_from_api().await;
        if models.iter().any(|model| model.id == requested) {
            return;
        }
        let suffix = format!("/{requested}");
        if let Some(matched) = models.iter().find(|model| model.id.ends_with(&suffix)) {
            tracing::debug!(
                provider = %self.provider_name,
                requested = %requested,
                resolved = %matched.id,
                "Resolved bare Unsloth model identifier via /v1/models"
            );
            request.model = matched.id.clone();
        }
    }
}
