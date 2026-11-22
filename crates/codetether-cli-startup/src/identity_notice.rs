//! Terminal-only onboarding; never writes into stdout or a service protocol.
use codetether_cli_command::Command;
use std::io::{IsTerminal, Write};
#[cfg(test)]
mod tests;

pub(crate) fn show(command: &Option<Command>) {
    let terminal = std::io::stdin().is_terminal()
        && std::io::stdout().is_terminal()
        && std::io::stderr().is_terminal();
    if eligible(command, terminal)
        && let Some(notice) = codetether_secrets::login::onboarding::notice()
    {
        let _ = writeln!(std::io::stderr().lock(), "{notice}\n");
    }
}

fn eligible(command: &Option<Command>, terminal: bool) -> bool {
    terminal
        && match command {
            Some(Command::Run(args)) => args.format == "default",
            Some(Command::Auth(_)) => true,
            // TUI has its own in-app notice; never emit for JSON, helpers or daemons.
            _ => false,
        }
}
