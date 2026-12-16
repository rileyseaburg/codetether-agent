//! Apply a phase preference to a single completion including transport retries.
use std::future::Future;
tokio::task_local! {
    static THINKING: bool;
}

/// Scope a Qwen4 reasoning preference to the current coding step.
///
/// # Arguments
/// * `enabled` — Phase preference, subordinate to explicit thinking settings.
/// * `completion` — Provider future to poll in this scope.
/// # Returns
/// The unchanged result of the future. Other tasks inherit no preference.
/// # Examples
/// ```
/// # async fn example() {
/// let value = codetether_provider_openai::with_qwen4_thinking(false, async { 42 }).await;
/// assert_eq!(value, 42);
/// # }
/// ```
pub async fn with_qwen4_thinking<F: Future>(enabled: bool, completion: F) -> F::Output {
    THINKING.scope(enabled, completion).await
}

pub(super) fn current() -> Option<bool> {
    THINKING.try_with(|flag| *flag).ok()
}

#[tokio::test]
async fn phase_preferences_are_scoped() {
    let get = |enabled| {
        with_qwen4_thinking(enabled, async {
            tokio::task::yield_now().await;
            current()
        })
    };
    assert_eq!(
        tokio::join!(get(true), get(false)),
        (Some(true), Some(false))
    );
    assert_eq!(current(), None);
}
