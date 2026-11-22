//! Decide whether the selected command needs the shared provider secrets manager.

use codetether_cli_command::Command;
use codetether_secrets as secrets;

/// Initialize configured provider secrets when the selected command needs them.
/// # Arguments
/// Receives the parsed command, TUI mode and credential-helper mode.
/// # Returns
/// Skips excluded commands or installs the configured secrets manager.
/// # Examples
/// ```no_run
/// async fn startup() {
///     codetether_cli_startup::vault::initialize(&None, true, false).await;
/// }
/// ```
pub async fn initialize(command: &Option<Command>, is_tui: bool, git_helper: bool) {
    if is_tui
        || git_helper
        || matches!(
            command,
            Some(Command::Clipboard(_) | Command::Windows(_) | Command::Vault(_))
        )
    {
        return;
    }
    match secrets::SecretsManager::from_env().await {
        Ok(manager) => {
            if let Some(report) = manager.spiffe_sync_report() {
                tracing::info!(
                    source = "spiffe", authenticated = true,
                    spiffe_id = %report.spiffe_id,
                    trust_domain = %report.trust_domain,
                    "Vault authentication verified through SPIRE"
                );
            } else if manager.is_connected() {
                tracing::info!(
                    source = "configured",
                    authenticated = "not_checked",
                    "Vault client configured; authentication has not been verified"
                );
            }
            let _ = secrets::init_from_manager(manager);
        }
        Err(_) => {
            tracing::warn!(
                command = "codetether vault",
                "Vault is not configured; use codetether vault url and codetether vault login"
            );
        }
    }
}
