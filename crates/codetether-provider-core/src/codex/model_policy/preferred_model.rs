//! Newest-model preference shared by default-model policies.
//!
//! Preference follows selector order: the first entry of [PREFERRED] that the
//! backend is known to offer wins. The latest live discovery is authoritative
//! once one exists in the process; before that the offline seed applies.

use crate::codex::model_catalog;

/// Models to prefer, newest first.
const PREFERRED: &[&str] = &["gpt-6.3-astra"];

/// Return the newest preferred model present in `catalog`.
///
/// # Arguments
///
/// * `catalog` — Model IDs the backend is known to offer.
///
/// # Returns
///
/// The first preferred model found, or `None` when none is offered.
///
/// # Examples
///
/// ```
/// use codetether_provider_core::codex::model_policy::preferred_from;
/// assert_eq!(
///     preferred_from(&["gpt-6-astra", "gpt-6.3-astra"]),
///     Some("gpt-6.3-astra")
/// );
/// assert_eq!(preferred_from(&["gpt-5.5"]), None);
/// ```
pub fn preferred_from(catalog: &[&str]) -> Option<&'static str> {
    PREFERRED
        .iter()
        .copied()
        .find(|model| catalog.contains(model))
}

/// Return the newest model the backend is known to offer.
///
/// Consults the latest live discovery when one has succeeded in this process,
/// otherwise the offline seed. Returns `None` when neither offers a preferred
/// model, so callers keep their previous default.
///
/// # Examples
///
/// ```
/// // A fresh process has no live discovery, so the offline seed applies.
/// assert_eq!(
///     codetether_provider_core::codex::model_policy::preferred_model(),
///     Some("gpt-6.3-astra")
/// );
/// ```
pub fn preferred_model() -> Option<&'static str> {
    preferred_from(model_catalog::current_models())
}

#[cfg(test)]
#[path = "preferred_model_tests.rs"]
mod tests;
