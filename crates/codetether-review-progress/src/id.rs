//! Bounded wire identifiers, never arbitrary diagnostic text.
use crate::ProgressError;
use serde::{Deserialize, Serialize};

/// Opaque identifier of 1–128 ASCII letters, digits, hyphens or underscores.
/// Callers must supply identifiers, never credentials or encoded tool output.
///
/// # Examples
/// ```
/// use codetether_review_progress::Id;
/// assert_eq!(Id::new("review-123").unwrap().as_str(), "review-123");
/// assert!(Id::new("raw output\n").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Id(String);
impl Id {
    /// Validate an opaque identifier.
    /// # Arguments
    /// `value` is an identifier, not user-visible descriptive text.
    /// # Returns
    /// A bounded identifier.
    /// # Errors
    /// Rejects empty, overlong, non-ASCII, or punctuated input.
    pub fn new(value: impl AsRef<str>) -> Result<Self, ProgressError> {
        let value = value.as_ref();
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(ProgressError::InvalidId);
        }
        Ok(Self(value.to_owned()))
    }
    /// Borrow the validated identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for Id {
    type Error = ProgressError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl From<Id> for String {
    fn from(value: Id) -> Self {
        value.0
    }
}
