//! Non-disclosing errors for progress admission and publication.
/// A rejected telemetry operation; never includes caller-supplied payloads.
///
/// # Examples
/// ```
/// use codetether_review_progress::ProgressError;
/// assert_eq!(ProgressError::Full.to_string(), "progress registry is full");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ProgressError {
    /// Capacity is zero or exceeds the supported allocation limit.
    #[error("invalid progress capacity")]
    InvalidCapacity,
    /// Identifier is empty, too long, or contains unsupported characters.
    #[error("invalid progress identifier")]
    InvalidId,
    /// No registry slot is free.
    #[error("progress registry is full")]
    Full,
    /// This review already exists, including retained terminal reviews.
    #[error("review already admitted")]
    Exists,
    /// Review is unknown or explicitly released.
    #[error("review not found")]
    Missing,
    /// Terminal snapshots are immutable.
    #[error("review is terminal")]
    Terminal,
    /// An active review cannot be released.
    #[error("review is still active")]
    Active,
    /// Monotonic sequence cannot be advanced without overflow.
    #[error("progress sequence exhausted")]
    Sequence,
    /// A heartbeat driver is already attached.
    #[error("heartbeat driver already running")]
    DriverRunning,
    /// Heartbeat interval must be positive and at most five seconds.
    #[error("invalid heartbeat interval")]
    InvalidInterval,
    /// Starting an asynchronous heartbeat requires a Tokio runtime.
    #[error("Tokio runtime required")]
    RuntimeUnavailable,
}
