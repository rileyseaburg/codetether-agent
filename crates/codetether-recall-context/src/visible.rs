//! Evidence the request already carries is not injected a second time.

use codetether_provider_core::Message;
use codetether_recall_index::render_excerpt;
use codetether_session_recall::RecallHit;

/// Whether a hit's excerpt is rendered, unchanged, from a run of `messages`.
///
/// Only a byte-for-byte match counts. Evidence that cannot be proven present is
/// left for injection, so an unfamiliar or malformed hit is never hidden.
///
/// # Arguments
///
/// * `messages` — Transcript the request will carry.
/// * `hit` — Recall hit to test.
///
/// # Returns
///
/// `true` when some contiguous run of `messages` renders exactly the excerpt.
pub(super) fn already_in(messages: &[Message], hit: &RecallHit) -> bool {
    match hit.end.checked_sub(hit.start) {
        Some(len) if len > 0 => messages
            .windows(len)
            .any(|window| render_excerpt(window, hit.start) == hit.excerpt),
        _ => false,
    }
}
