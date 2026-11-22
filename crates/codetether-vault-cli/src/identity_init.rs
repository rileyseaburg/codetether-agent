//! Offline customer identity templates; generation never reads saved credentials.
use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use std::{fs::OpenOptions, io::Write, path::PathBuf};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum Method {
    Device,
    Oidc,
    Spiffe,
}

#[derive(clap::Args, Clone, Debug)]
pub(crate) struct Args {
    /// Authentication template: device IdP, Vault browser OIDC, or SPIFFE workload.
    #[arg(long, value_enum, default_value = "device")]
    pub method: Method,
    /// New TOML file to create; existing files are never overwritten.
    #[arg(long, default_value = "customer-identity.toml")]
    pub file: PathBuf,
}

pub(crate) fn execute(args: Args) -> Result<()> {
    ensure!(
        args.file.extension().is_some_and(|ext| ext == "toml"),
        "Identity templates require a .toml filename"
    );
    let text = match args.method {
        Method::Device => include_str!("identity_templates/device.toml"),
        Method::Oidc => include_str!("identity_templates/oidc.toml"),
        Method::Spiffe => include_str!("identity_templates/spiffe.toml"),
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args.file)
        .with_context(|| {
            format!(
                "Cannot create {}; existing files are never overwritten",
                args.file.display()
            )
        })?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    println!(
        "Created {}. Replace example values for your organization.",
        args.file.display()
    );
    println!(
        "Next: codetether vault identity set --file <your-file.toml>, then codetether vault login."
    );
    println!("No profile changed or authentication attempted. Configure Vault trust separately.");
    Ok(())
}
