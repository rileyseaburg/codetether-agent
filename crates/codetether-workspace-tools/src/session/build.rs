use super::Factory;
use codetether_provider_core::Provider;
use std::{path::Path, sync::Arc};
/// Build a session catalog whose shell and LSP tools target the workspace.
/// # Arguments
/// * `provider`, `model` — Completion backend and selected model.
/// * `cwd` — Assigned session working directory.
/// * `prior_context_allowed` — Whether historical-context tools remain available.
/// * `autonomous` — Whether to remove tools requiring live user interaction.
/// # Returns
/// The configured shared registry with a weakly bound batch tool.
/// # Examples
/// ```no_run
/// # fn build<H: codetether_workspace_tools::session::Factory>(provider: std::sync::Arc<dyn codetether_provider_core::Provider>) {
/// let _registry = codetether_workspace_tools::session::registry_for_cwd::<H>(provider, "model", std::path::Path::new("."), false, true);
/// # }
/// ```
pub fn registry_for_cwd<H: Factory>(
    provider: Arc<dyn Provider>,
    model: &str,
    cwd: &Path,
    prior_context_allowed: bool,
    autonomous: bool,
) -> Arc<H::Registry> {
    super::configured::build::<H>(
        provider,
        model,
        cwd,
        prior_context_allowed,
        autonomous,
        H::commands,
    )
}
