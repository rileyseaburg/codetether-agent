//! Distinguish accounting failures from retryable provider failures.
/// Marks a journal failure that must stop execution before response handling.
///
/// The original storage error remains in the error chain for diagnostics.
/// # Examples
/// ```
/// let error = anyhow::anyhow!("storage unavailable")
///     .context(codetether_prompt_loop::usage::AccountingFailed);
/// assert!(error.is::<codetether_prompt_loop::usage::AccountingFailed>());
/// ```
#[derive(Debug, thiserror::Error)]
#[error("Failed to persist goal usage; execution stopped")]
pub struct AccountingFailed;
