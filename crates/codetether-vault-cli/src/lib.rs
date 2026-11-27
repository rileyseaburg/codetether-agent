//! First-class Vault management without a model or initialized provider registry.
//!
//! Import public settings with `vault identity set --file PATH`, inspect them
//! with `vault identity show`, then use `vault login` to reuse the saved method.
//! Explicit `vault login token|oidc|device|spiffe` commands remain available.

mod args;
mod device;
mod device_args;
pub(crate) mod help;
#[cfg(test)]
mod help_tests;
mod identity;
mod identity_init;
#[cfg(test)]
mod identity_init_tests;
mod identity_login;
mod identity_setup;
#[cfg(test)]
mod identity_tests;
mod login;
mod oidc;
#[cfg(test)]
mod profile_tests;
mod settings;
mod spiffe;
mod spiffe_args;
mod spiffe_diag;
mod spiffe_doctor;
mod spiffe_setup;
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
        args::Action::Spiffe(args) => {
            let is_setup = matches!(args.action, Some(spiffe_args::SpiffeAction::Setup(_)));
            let out = spiffe::execute(args).await;
            if is_setup {
                return out.context(
                    "Guided SPIRE setup failed; review the cause below and run 'codetether vault spiffe doctor' or retry 'codetether vault spiffe setup'.",
                );
            }
            out
        }
        args::Action::Identity {
            action: identity::Action::Setup(args),
        } => return identity_setup::execute(args).await
            .context("Guided identity setup failed; review the cause below. Retry with codetether vault identity setup. This wizard cannot change SPIRE enrollment or Vault trust."),
        args::Action::Identity { action } => identity::execute(action),
        args::Action::Login { method, no_browser } => match method {
            Some(method) => login::run(method).await,
            None => identity_login::run(no_browser).await,
        },
    };
    attach_recovery_context(result)
}

pub(crate) fn attach_recovery_context(result: anyhow::Result<()>) -> anyhow::Result<()> {
    use anyhow::Context;
    match result {
        Ok(()) => Ok(()),
        Err(err) if spiffe_diag::is_spire_socket_error(&err) => {
            let guidance = spiffe_diag::spire_recovery_guidance(&err);
            Err(err).context(guidance)
        }
        Err(err) => Err(err).context(help::WORKFLOW),
    }
}
