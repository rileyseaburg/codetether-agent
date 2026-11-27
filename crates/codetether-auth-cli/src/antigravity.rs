//! Personal Google account sign-in and Antigravity credential lifecycle.
use clap::Parser;

/// Interactive Google sign-in for the `gemini-cli` / Antigravity provider.
///
/// # Examples
/// ```rust
/// use clap::Parser;
/// let args = codetether_auth_cli::AntigravityAuthArgs::parse_from(["antigravity"]);
/// assert_eq!(args.project, None);
/// ```
#[derive(Parser, Debug)]
pub struct AntigravityAuthArgs {
    /// Optional Google Cloud project ID for Workspace / licensed accounts.
    #[arg(long, env = "GOOGLE_CLOUD_PROJECT")]
    pub project: Option<String>,
    /// Start a fresh Google sign-in instead of importing the `agy` credential cache.
    /// Application configuration comes from Vault; personal users need no Cloud project.
    #[arg(long)]
    pub login: bool,
}

#[path = "antigravity_auth.rs"]
pub(super) mod auth;
#[path = "antigravity_backend.rs"]
mod backend;
#[path = "antigravity_cache.rs"]
mod cache;
#[path = "antigravity_config.rs"]
mod config;
#[cfg(test)]
#[path = "antigravity_environment_tests.rs"]
mod environment_tests;
#[cfg(test)]
#[path = "antigravity_failure_tests.rs"]
mod failure_tests;
#[cfg(test)]
#[path = "antigravity_filesystem_tests.rs"]
mod filesystem_tests;
#[path = "antigravity_flow.rs"]
mod flow;
#[cfg(test)]
#[path = "antigravity_journey_tests.rs"]
mod journey_tests;
#[path = "antigravity_login.rs"]
mod login;
#[path = "antigravity_store.rs"]
mod store;
#[cfg(test)]
#[path = "antigravity_test_host.rs"]
mod test_host;
#[cfg(test)]
#[path = "antigravity_vault_fixture.rs"]
mod vault_fixture;
