//! No overwrite, no reread race, no profile replacement before authentication.
use anyhow::{Result, ensure};
use codetether_secrets::login::{IdentityConfig, Profile};
use std::{fs::OpenOptions, io::Write, path::Path};

pub(super) fn check_path(path: &Path) -> Result<()> {
    ensure!(
        path.extension().is_some_and(|ext| ext == "toml"),
        "Setup requires a .toml filename"
    );
    ensure!(!path.try_exists()?, "Existing files are never overwritten");
    Ok(())
}
pub(super) fn write(path: &Path, config: &IdentityConfig) -> Result<()> {
    check_path(path)?;
    config.validate()?;
    let text = toml::to_string_pretty(config)?;
    ensure!(text.len() <= 65536, "Identity declaration exceeds 64 KiB");
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(())
}
pub(crate) async fn activate(config: IdentityConfig, no_browser: bool) -> Result<()> {
    config.validate()?;
    let profile = Profile::without_token(codetether_secrets::login::normalize(&config.address)?);
    crate::login::run_profile(
        crate::identity_login::method(config.auth, no_browser),
        profile,
    )
    .await
}
