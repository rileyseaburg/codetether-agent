//! Explicit import/export of public settings, never credentials or remote trust.
use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use codetether_secrets::login::{self, IdentityConfig};
use std::{io::Read, path::PathBuf};

#[derive(Subcommand, Clone, Debug)]
pub(crate) enum Action {
    /// Guided setup: detect local defaults, ask questions, write TOML and offer login.
    #[command(after_help = super::help::IDENTITY)]
    Setup(super::identity_setup::Args),
    /// Generate a commented TOML template without importing or authenticating.
    #[command(after_help = super::help::IDENTITY)]
    Init(super::identity_init::Args),
    /// Import JSON or TOML; clears old credentials even when the URL is unchanged.
    #[command(after_help = super::help::IDENTITY)]
    Set {
        /// Local public declaration (max 64 KiB); .toml selects TOML, otherwise JSON.
        #[arg(long)]
        file: PathBuf,
    },
    /// Print the public declaration, never the stored Vault token.
    #[command(after_help = super::help::IDENTITY)]
    Show,
}

pub(crate) fn execute(action: Action) -> Result<()> {
    match action {
        Action::Setup(_) => anyhow::bail!("Guided setup requires the async command dispatcher"),
        Action::Init(args) => super::identity_init::execute(args)?,
        Action::Set { file } => {
            let mut text = String::new();
            std::fs::File::open(&file)?
                .take(65537)
                .read_to_string(&mut text)?;
            ensure!(text.len() <= 65536, "Identity declaration exceeds 64 KiB");
            let config: IdentityConfig = if file.extension().is_some_and(|ext| ext == "toml") {
                toml::from_str(&text)
                    .map_err(|_| anyhow::anyhow!("Invalid identity TOML schema"))?
            } else {
                serde_json::from_str(&text)
                    .map_err(|_| anyhow::anyhow!("Invalid identity JSON schema"))?
            };
            config.validate()?;
            let mut profile = login::Profile::without_token(login::normalize(&config.address)?);
            profile.identity = Some(config.auth);
            login::save(&profile)?;
            println!("Identity saved; old credentials cleared. Run codetether vault login.");
        }
        Action::Show => println!("{}", serde_json::to_string_pretty(&current()?)?),
    }
    Ok(())
}

pub(crate) fn current() -> Result<IdentityConfig> {
    let profile =
        login::load()?.context("No saved identity; use vault identity set --file PATH")?;
    let auth = profile
        .identity
        .or_else(|| {
            profile
                .spiffe
                .map(|settings| login::IdentityAuth::Spiffe { settings })
        })
        .context("No saved identity; use vault identity set --file PATH")?;
    Ok(IdentityConfig {
        address: profile.address,
        auth,
    })
}
