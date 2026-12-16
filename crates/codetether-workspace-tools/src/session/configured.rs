//! Workspace composition with a caller-owned command registry.
use super::{Factory, autonomous, batch, file_uri};
use crate::Registry;
use codetether_provider_core::Provider;
use std::{path::Path, sync::Arc};
/// Build tools with custom command ownership.
/// # Arguments
/// `provider`, `model`, and `cwd` select execution context; the flags restrict
/// context and interaction. `commands` installs the command tools.
/// # Returns
/// A shared registry including a weakly bound batch tool.
/// See [`super::registry_for_cwd`] for the default composition.
/// # Examples
/// ```no_run
/// # fn bind<H: codetether_workspace_tools::session::Factory>(provider: std::sync::Arc<dyn codetether_provider_core::Provider>) {
/// let _tools = codetether_workspace_tools::session::configured::build::<H>(
///     provider, "model", std::path::Path::new("."), true, false, H::commands,
/// );
/// # }
/// ```
pub fn build<H: Factory>(
    provider: Arc<dyn Provider>,
    model: &str,
    cwd: &Path,
    prior_context_allowed: bool,
    autonomous: bool,
    commands: impl FnOnce(&mut H::Registry, &Path),
) -> Arc<H::Registry> {
    let mut registry = H::provider(Arc::clone(&provider), model.to_string());
    H::application_mcp(&mut registry);
    commands(&mut registry, cwd);
    registry.register(Arc::new(codetether_skill_tool::SkillTool::for_workspace(
        cwd,
    )));
    registry.register(H::lsp(file_uri::build(cwd)));
    H::search(&mut registry, provider);
    if !prior_context_allowed {
        H::remove_prior_context(&mut registry);
    }
    if autonomous {
        autonomous::restrict(&mut registry);
    }
    batch::with_batch::<H>(registry)
}
