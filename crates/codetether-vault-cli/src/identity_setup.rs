//! Explicit guided setup; startup never triggers prompts or network traffic.
mod defaults;
mod finish;
mod form;
mod persist;
mod pins;
pub(crate) mod prompt;
mod role;
mod spiffe;
#[cfg(test)]
pub(crate) mod tests;
use anyhow::{Result, ensure};
use std::{
    io::{self, IsTerminal},
    path::PathBuf,
};

#[derive(clap::Args, Clone, Debug)]
pub(crate) struct Args {
    /// New TOML file; existing files are never overwritten.
    #[arg(long, default_value = "customer-identity.toml")]
    file: PathBuf,
    /// Do not open a browser during the optional login step.
    #[arg(long)]
    no_browser: bool,
}

pub(crate) async fn execute(args: Args) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        "Guided setup requires a terminal; use identity init/set for automation"
    );
    persist::check_path(&args.file)?;
    let defaults = defaults::load()?;
    let mut ui = prompt::Prompt {
        input: io::BufReader::new(io::stdin()),
        output: io::stderr(),
    };
    ui.say("Defaults come from public saved settings/environment and known local socket paths, not network scans. Review every value. Never enter tokens or client secrets.")?;
    let config = form::collect(&mut ui, &defaults).await?;
    finish::run(ui, config, &args.file, args.no_browser).await
}
