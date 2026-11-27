//! Non-disclosing errors for evidence storage and validation.
/// Failures never embed file contents or signing keys.
///
/// # Examples
/// ```
/// use codetether_review_evidence::Error;
/// assert!(matches!(Error::Integrity, Error::Integrity));
/// ```
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An invalid selection or identity was supplied.
    #[error("invalid evidence input")]
    InvalidInput,
    /// Capability-relative filesystem access failed.
    #[error("evidence filesystem operation failed")]
    Io(#[from] std::io::Error),
    /// Encoding or decoding an evidence record failed.
    #[error("invalid evidence encoding")]
    Encoding(#[from] serde_json::Error),
    /// Bytes or signatures did not match the expected identity.
    #[error("evidence integrity check failed")]
    Integrity,
}
/// Library result type; callers decide whether failures require fresh review.
pub type Result<T> = std::result::Result<T, Error>;
