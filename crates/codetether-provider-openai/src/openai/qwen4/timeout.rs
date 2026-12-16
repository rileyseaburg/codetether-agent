//! Clamp local timeout overrides to the supported range.
use super::QWEN4_DEFAULT_TIMEOUT_SECS;
use std::time::Duration;
pub(in super::super) fn request_timeout() -> Duration {
    let secs = ["CODETETHER_QWEN4_TIMEOUT", "QWEN4_TIMEOUT"]
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|&secs| secs > 0)
        .unwrap_or(QWEN4_DEFAULT_TIMEOUT_SECS)
        .clamp(10, 3_600);
    Duration::from_secs(secs)
}
