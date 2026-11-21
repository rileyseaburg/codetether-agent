//! First-class Vault management without a model or initialized provider registry.
//!
//! Use `vault url`, `vault login token|oidc|device|spiffe`, `vault spiffe`,
//! `vault status`, and `vault logout`.

mod args;
mod device;
mod device_args;
pub(crate) mod help;
mod login;
mod oidc;
mod settings;
mod spiffe;
mod spiffe_args;
mod spiffe_source;
#[cfg(test)]
mod spiffe_tests;
mod status;
mod terminal_guard;
mod token_event;
mod token_input;
mod token_stdin;
pub use args::VaultArgs;

/// Execute a Vault management command independently of normal provider startup.
///
/// # Arguments
/// * `args` — Parsed Vault command; an omitted action displays status.
/// # Returns
/// Success after displaying status or safely persisting settings.
/// # Errors
/// Returns errors for invalid URLs, failed authentication, unsafe credentials or I/O.
/// # Examples
/// ```no_run
/// # async fn example(args: codetether_vault_cli::VaultArgs) -> anyhow::Result<()> {
/// codetether_vault_cli::execute(args).await
/// # }
/// ```
pub async fn execute(args: VaultArgs) -> anyhow::Result<()> {
    use anyhow::Context;
    let result = match args.action.unwrap_or(args::Action::Status) {
        args::Action::Status => status::status().await,
        args::Action::Url { address } => settings::url(&address),
        args::Action::Logout => settings::logout(),
        args::Action::Spiffe(args) => spiffe::status(&args).await,
        args::Action::Login { method } => login::run(method).await,
    };
    result.context(help::WORKFLOW)
}
