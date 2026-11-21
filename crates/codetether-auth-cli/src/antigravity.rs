//! Authentication arguments for Google Antigravity OAuth.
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

    /// Start a fresh OAuth login instead of importing the `agy` credential cache.
    #[arg(long)]
    pub login: bool,
}
