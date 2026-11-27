//! Native bindings for shared session workspace composition.
use crate::{provider::Provider, tool::ToolRegistry};
#[cfg(test)]
use codetether_workspace_tools::session::autonomous;
use std::{path::Path, sync::Arc};
#[cfg(test)]
#[path = "workspace_tools/autonomous_tests.rs"]
mod autonomous_tests;
pub(crate) fn registry_for_cwd(
    provider: Arc<dyn Provider>,
    model: &str,
    cwd: &Path,
    prior_context_allowed: bool,
    autonomous: bool,
    commands: Arc<codetether_application_registry::commands::Registry>,
) -> Arc<ToolRegistry> {
    codetether_workspace_tools::session::configured::build::<
        crate::swarm::executor::workspace_registry::RegistryHost,
    >(
        provider,
        model,
        cwd,
        prior_context_allowed,
        autonomous,
        |registry, cwd| {
            codetether_application_registry::commands::register_shared(
                registry,
                Some(cwd.to_path_buf()),
                commands,
            );
        },
    )
}

#[cfg(all(test, unix))]
#[path = "workspace_tools/command_tests.rs"]
mod command_tests;
