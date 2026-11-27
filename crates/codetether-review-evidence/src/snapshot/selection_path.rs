//! Conservative path boundaries, in addition to the owner's authorization.
use crate::{Error, Result};
use std::path::{Path, PathBuf};

pub(super) fn normalize(root: &Path, path: &Path) -> Result<PathBuf> {
    let path = crate::paths::normalize(root, path)?;
    if path.as_os_str().len() > 4096 || path.components().count() > 64 {
        return Err(Error::InvalidInput);
    }
    for part in path.components() {
        let name = part
            .as_os_str()
            .to_str()
            .ok_or(Error::InvalidInput)?
            .to_ascii_lowercase();
        if matches!(
            name.as_str(),
            ".git"
                | ".ssh"
                | ".aws"
                | ".azure"
                | ".gnupg"
                | ".npmrc"
                | ".pypirc"
                | "credentials"
                | "credentials.json"
                | "secrets"
                | ".secrets"
                | "id_rsa"
                | "id_ed25519"
        ) || name.starts_with(".codetether")
            || name == ".env"
            || name.starts_with(".env.")
            || name.ends_with(".pem")
            || name.ends_with(".key")
        {
            return Err(Error::InvalidInput);
        }
    }
    Ok(path)
}
