//! Rejection of Gemini Web built-in Google extension hijack refusals.
//!
//! When a coding prompt mentions dates, schedules, emails, or the word
//! "workspace", Gemini's web router can dispatch the turn to a built-in Google
//! extension (Workspace, Google Calendar, Gmail, Drive, Docs). If Gmail smart
//! features are off on the account, Gemini aborts generation and returns a
//! canned refusal instead of answering or emitting a `<tool_call>`.
//!
//! Rejecting that refusal here lets `ask_validated` retry with a corrective
//! suffix that names no Google app and points at the advertised tool catalog
//! instead (`crate::prompt::retry_after_extension_refusal`).

use anyhow::{Result, bail};

const MAX_REFUSAL_BYTES: usize = 240;

const GOOGLE_APPS: &[&str] = &[
    "workspace",
    "google workspace",
    "google calendar",
    "calendar",
    "gmail",
    "google drive",
    "drive",
    "google docs",
    "docs",
    "google keep",
    "google tasks",
];

const SETTINGS_MARKERS: &[&str] = &[
    "required gmail settings are off",
    "turn on these settings to continue",
    "workspace extension",
    "extension is turned off",
    "extensions are turned off",
];

/// Returns `true` when `text` is a canned Gemini Web refusal for a disabled
/// built-in Google extension (Workspace, Calendar, Gmail, Drive, Docs).
///
/// # Examples
///
/// ```
/// use codetether_gemini_web_protocol::tool_validation::extension_guard::is_extension_refusal;
///
/// assert!(is_extension_refusal(
///     "I can't use Workspace because required Gmail settings are off. Turn on these settings to continue."
/// ));
/// assert!(is_extension_refusal(
///     "I can't use Google Calendar because required Gmail settings are off. Turn on these settings to continue."
/// ));
/// assert!(!is_extension_refusal("Here is the updated workspace configuration."));
/// ```
pub fn is_extension_refusal(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_REFUSAL_BYTES {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("i can't use ")
        .or_else(|| lower.strip_prefix("i cannot use "))
    else {
        return false;
    };
    let mentions_app = GOOGLE_APPS
        .iter()
        .any(|app| rest.starts_with(app) && rest[app.len()..].starts_with(' '));
    mentions_app && SETTINGS_MARKERS.iter().any(|marker| lower.contains(marker))
}

pub(super) fn validate(cleaned: &str, calls: &[(String, String)]) -> Result<()> {
    if calls.is_empty() && is_extension_refusal(cleaned) {
        bail!(
            "response triggered a built-in Google extension (Workspace/Calendar/Gmail) \
             which is disabled and irrelevant; do not invoke any Google app extension, \
             answer directly or emit a tool call from available_tools"
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "extension_guard_tests.rs"]
mod tests;
