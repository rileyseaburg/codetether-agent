//! Error deserialization for DeepSeek API responses.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct DsError {
    pub error: DsErrorDetail,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DsErrorDetail {
    pub message: String,
    #[serde(default, rename = "type")]
    pub error_type: Option<String>,
}

impl std::fmt::Display for DsErrorDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)?;
        if let Some(kind) = &self.error_type {
            write!(f, " ({kind})")?;
        }
        Ok(())
    }
}
