//! Keep the HTTP status and provider error type for retry classification.
use super::error::DsError;

pub(super) fn map_error(code: u16, body: &str) -> anyhow::Error {
    if let Ok(err) = serde_json::from_str::<DsError>(body) {
        anyhow::anyhow!("DeepSeek API error: {code} {}", err.error)
    } else {
        anyhow::anyhow!("DeepSeek API error: {code} {body}")
    }
}
