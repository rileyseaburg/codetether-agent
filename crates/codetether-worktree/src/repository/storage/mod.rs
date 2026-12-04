//! Bound worker checkout preparation without pruning retained work.
//!
//! Use [`guard_preparation`] around cloning or refreshing, before registration.
use anyhow::Result;
use std::{future::Future, path::Path};
#[cfg(test)]
mod tests;

/// Run checkout preparation within the configured storage budget.
/// # Arguments
/// `root` is the managed checkout root; `target` is its direct child.
/// `work` must contain only preparation, not registration or task enqueueing.
/// # Returns
/// The preparation result when storage admission succeeds.
/// # Errors
/// Returns preparation, configuration, filesystem or budget errors.
/// # Examples
/// ```rust,no_run
/// # async fn example() -> anyhow::Result<()> {
/// # Ok(()) }
/// ```