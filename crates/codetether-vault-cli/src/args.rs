//! Parsing for model-independent Vault configuration and login commands.

use clap::{Args, Subcommand};

/// Vault management arguments; no subcommand displays status.
///
/// # Examples
/// ```
/// use clap::Parser;
/// #[derive(Parser)]
/// struct Cli { #[command(flatten)] vault: codetether_vault_cli::VaultArgs }
/// let cli = Cli::try_parse_from(["vault", "status"]);
/// assert!(cli.is_ok());
/// ```
#[derive(Args, Debug, Clone)]
#[command(after_help = super::help::IDENTITY)]
pub struct VaultArgs {
    #[command(subcommand)]
    pub(crate) action: Option<Action>,
}
/// Operations deliberately independent of provider credentials.
#[derive(Subcommand, Debug, Clone)]
pub(crate) enum Action {
    /// Show the effective address and credential source, never the token.
    Status,
    /// Set the Vault URL; changing it clears credentials and the identity declaration.
    Url { address: String },
    /// Authenticate using the saved identity, or select an explicit login method.
    #[command(after_help = super::help::IDENTITY)]
    Login {
        #[command(subcommand)]
        method: Option<Login>,
        /// Show instructions instead of opening a browser for saved login.
        #[arg(long)]
        no_browser: bool,
    },
    /// Inspect, diagnose, or run guided setup for the local SPIRE workload agent.
    #[command(after_help = super::help::SPIFFE)]
    Spiffe(super::spiffe_args::SpiffeArgs),
    /// Clear saved credentials and identity settings (does not revoke external tokens).
    Logout,
    /// Import or show public SPIFFE, browser OIDC or device OIDC identity settings.
    #[command(after_help = super::help::IDENTITY)]
    Identity {
        #[command(subcommand)]
        action: super::identity::Action,
    },
}
/// Explicit login mechanisms; no token is accepted as a command-line argument.
#[derive(Subcommand, Debug, Clone)]
pub(crate) enum Login {
    /// Hidden token prompt, or read a token from stdin for automation.
    #[command(after_help = super::help::WORKFLOW)]
    Token {
        #[arg(long)]
        stdin: bool,
    },
    /// Browser OIDC through Vault's configured auth mount (requires Vault CLI).
    Oidc {
        #[arg(long, default_value = "oidc")]
        mount: String,
        #[arg(long, default_value = "codetether")]
        role: String,
        #[arg(long)]
        no_browser: bool,
    },
    /// IdP device authorization followed by exchange through a Vault JWT role.
    Device(super::device_args::DeviceArgs),
    /// Exchange a SPIRE-synced SPIFFE JWT-SVID through Vault's `spiffe` auth mount.
    Spiffe(super::spiffe_args::SpiffeLoginArgs),
}
