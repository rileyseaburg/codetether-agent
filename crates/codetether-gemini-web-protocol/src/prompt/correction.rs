//! Corrective suffix chosen by what the rejected response actually was.
//!
//! A built-in Google extension refusal means Gemini's server-side router
//! already dispatched this turn to a Google app. Re-sending that app's name
//! would re-prime the same route, so this correction is fixed text that names
//! no app and points at the advertised tool catalog instead.

use super::{retry, retry::RESERVE_BYTES};
use crate::tool_validation::extension_guard::is_extension_refusal;

/// Suffix appended after a built-in extension refusal. Names no Google app or
/// extension on purpose; see the module docs.
pub(super) const REFUSAL_SUFFIX: &str = concat!(
    "System: Your previous reply was a canned refusal and did not address the request. ",
    "Do not repeat it and do not mention that app again. ",
    "This request needs none of your built-in apps: answer the latest user message ",
    "directly from the conversation, or, if a step requires one of the listed tools, ",
    "emit exactly one call in the gemini_web_tool_protocol format from the rules ",
    "and then stop."
);

// `retry_after_extension_refusal` appends `\n` + suffix, so the suffix must be
// strictly shorter than the window reserve `render` already holds for it.
// Checked at compile time so it holds in every profile.
const _: () = assert!(REFUSAL_SUFFIX.len() < RESERVE_BYTES);

/// Append the fixed correction for a built-in extension refusal.
///
/// The result grows by at most `RESERVE_BYTES`, which [`super::render`]
/// already reserves, so it cannot overflow the prompt window.
///
/// # Examples
///
/// ```
/// use codetether_gemini_web_protocol::prompt::retry_after_extension_refusal;
///
/// let corrected = retry_after_extension_refusal("User: list the files");
/// assert!(corrected.starts_with("User: list the files\nSystem: "));
/// assert!(!corrected.to_ascii_lowercase().contains("gmail"));
/// ```
pub fn retry_after_extension_refusal(original: &str) -> String {
    format!("{original}\n{REFUSAL_SUFFIX}")
}

/// Choose the corrective prompt for a response rejected by tool validation.
///
/// An extension refusal gets the fixed [`retry_after_extension_refusal`]
/// suffix; every other rejection gets the generic [`retry`], which quotes the
/// validation error so the model can fix the specific protocol fault.
///
/// # Examples
///
/// ```
/// use codetether_gemini_web_protocol::prompt::{correction, retry_after_extension_refusal};
///
/// let refusal = "I can't use Google Calendar because required Gmail settings are off. \
///                Turn on these settings to continue.";
/// let routed = correction("User: hi", refusal, "response triggered a built-in extension");
/// assert_eq!(routed, retry_after_extension_refusal("User: hi"));
/// assert!(!routed.contains("response triggered"));
/// ```
pub fn correction(original: &str, rejected: &str, error: &str) -> String {
    if is_extension_refusal(rejected) {
        retry_after_extension_refusal(original)
    } else {
        retry(original, error)
    }
}

#[cfg(test)]
#[path = "correction_tests.rs"]
mod tests;
