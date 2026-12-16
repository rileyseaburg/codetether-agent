//! First-party OpenAI API model memory: the latest live `/models` listing.
//!
//! The regular OpenAI provider stores every successful listing here so
//! synchronous default-model policies prefer a model only after the API has
//! confirmed the key may use it. Nothing is assumed before a listing.

use std::sync::RwLock;

/// Models to prefer once the API lists them, newest first.
const PREFERRED: &[&str] = &["gpt-6.3-astra"];

static LISTED: RwLock<Option<Vec<String>>> = RwLock::new(None);

/// Remember the model IDs returned by the latest successful live listing.
///
/// # Arguments
///
/// * `models` — Every model ID the API returned, in any order.
///
/// # Examples
///
/// ```
/// codetether_provider_core::openai_model_catalog::store(vec!["gpt-4o".to_string()]);
/// assert_eq!(
///     codetether_provider_core::openai_model_catalog::preferred_model(),
///     None
/// );
/// ```
pub fn store(models: Vec<String>) {
    if let Ok(mut slot) = LISTED.write() {
        *slot = Some(models);
    }
}

/// The newest preferred model in `listed`, or `None` when absent.
///
/// # Arguments
///
/// * `listed` — Model IDs the API is known to offer.
///
/// # Returns
///
/// The first preferred model found, or `None` when none is listed.
///
/// # Examples
///
/// ```
/// let listed = vec!["o3".to_string(), "gpt-6.3-astra".to_string()];
/// assert_eq!(
///     codetether_provider_core::openai_model_catalog::preferred_from(&listed),
///     Some("gpt-6.3-astra")
/// );
/// ```
pub fn preferred_from(listed: &[String]) -> Option<&'static str> {
    PREFERRED
        .iter()
        .copied()
        .find(|model| listed.iter().any(|id| id == *model))
}

/// The newest preferred model the API has listed, if any.
///
/// # Returns
///
/// `None` until a live listing in this process contained a preferred model.
///
/// # Examples
///
/// ```
/// // A fresh process has not listed the API's models yet.
/// assert_eq!(
///     codetether_provider_core::openai_model_catalog::preferred_model(),
///     None
/// );
/// ```
pub fn preferred_model() -> Option<&'static str> {
    let listed = LISTED.read().ok()?;
    listed.as_ref().and_then(|listed| preferred_from(listed))
}

#[cfg(test)]
#[path = "openai_model_catalog_tests.rs"]
mod tests;
