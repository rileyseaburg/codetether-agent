//! Separate file creation and login consent; retain the file on failure.
use super::{persist, prompt::Prompt};
use anyhow::Result;
use codetether_secrets::login::IdentityConfig;
use std::{
    io::{BufRead, Write},
    path::Path,
};
pub(super) async fn run<R: BufRead, W: Write>(
    mut ui: Prompt<R, W>,
    config: IdentityConfig,
    file: &Path,
    no_browser: bool,
) -> Result<()> {
    config.validate()?;
    let text = toml::to_string_pretty(&config)?;
    ui.say(&format!(
        "Review public configuration for {}:\n{text}",
        file.display()
    ))?;
    if !ui.confirm("Create this TOML file?")? {
        return Ok(());
    }
    persist::write(file, &config)?;
    ui.say("File created. Vault/IdP trust and your saved login are unchanged.")?;
    if !ui.confirm("Authenticate now and replace the saved login only on success?")? {
        ui.say("To activate later: codetether vault identity set --file <this-file>, then codetether vault login.")?;
        return Ok(());
    }
    drop(ui);
    persist::activate(config, no_browser).await.map_err(|error| {
        anyhow::anyhow!("Setup did not finish; generated TOML retained at {}. Authentication failures preserve the existing saved login. {error}", file.display())
    })
}
