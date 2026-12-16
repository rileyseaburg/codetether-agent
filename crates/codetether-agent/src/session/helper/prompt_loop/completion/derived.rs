//! Derivation of provider history and proactive LSP context.

use super::super::Runner;
use crate::provider::Message;
use crate::session::{DerivePolicy, DerivedContext};
use anyhow::Result;

/// Derives the bounded message history for a provider attempt.
///
/// # Errors
///
/// Returns an error when context derivation or compaction fails.
pub(super) async fn derive(
    runner: &mut Runner<'_>,
    policy: DerivePolicy,
    keep: Option<usize>,
) -> Result<DerivedContext> {
    super::super::inference::prepare(runner).await?;
    let policy = super::super::inference::policy(runner, policy);
    super::super::inference::working_set::derive(runner, policy, keep).await
}

/// Builds optional proactive language-server context for `step`.
///
/// Bounded by a short timeout (`CODETETHER_PROACTIVE_LSP_TIMEOUT_MS`, default 500ms)
/// so cold-starting a language server never stalls Step 1 before the first LLM request.
pub(super) async fn lsp(runner: &Runner<'_>, step: usize) -> Option<Message> {
    if !super::super::inference::prefetch(runner) {
        return None;
    }
    let timeout_ms = std::env::var("CODETETHER_PROACTIVE_LSP_TIMEOUT_MS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(500);
    if timeout_ms == 0 {
        return None;
    }
    let fut = super::super::super::router::build_proactive_lsp_context_message(
        &runner.inner.model.provider_name,
        step,
        &runner.inner.model.registry,
        &runner.inner.session.messages,
        &runner.inner.workspace.cwd,
    );
    match tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), fut).await {
        Ok(msg) => msg,
        Err(_) => {
            tracing::debug!(
                step,
                timeout_ms,
                "Skipped proactive LSP prefetch after timeout"
            );
            None
        }
    }
}
