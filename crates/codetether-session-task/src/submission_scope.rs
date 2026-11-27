//! Future-local identity binding; unrelated spawned tasks do not inherit it.
use crate::ReviewSubmission;
use std::future::Future;

tokio::task_local! {
    static SUBMISSION: Option<ReviewSubmission>;
}

/// Scope one negotiated completion invocation to a trusted retry descriptor.
///
/// # Arguments
/// * `submission` — Retained descriptor, or `None` to mask any outer binding.
/// * `future` — Unpolled invocation inside the matching authenticated owner.
/// # Returns
/// The invocation result; the prior binding is restored on return or drop.
/// Tokio-spawned futures do not inherit this scope. This supplies identity only,
/// not host authority, spending permission, or a new execution lease.
/// # Examples
/// ```text
/// let result = owner.scope(with_review_submission(
///     Some(original_submission.clone()), tool.execute(arguments),
/// )).await?;
/// // Unknown outcome: retain original_submission for retry, never mint a new ID.
/// ```
pub async fn with_review_submission<T>(
    submission: Option<ReviewSubmission>,
    future: impl Future<Output = T>,
) -> T {
    SUBMISSION.scope(submission, future).await
}

pub(crate) fn current() -> Option<ReviewSubmission> {
    SUBMISSION.try_with(Clone::clone).ok().flatten()
}
