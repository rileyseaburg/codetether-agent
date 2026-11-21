//! Classify rejected Vault token errors and build replacement token clients.

use crate::SecretsManager;
use anyhow::{Context, Result};
use vaultrs::{
    client::{VaultClient, VaultClientSettingsBuilder},
    error::ClientError,
};

impl SecretsManager {
    pub(super) fn should_refresh_vault_token(err: &ClientError) -> bool {
        match err {
            ClientError::APIError { code, errors } => {
                *code == 403
                    || errors.iter().any(|msg| {
                        let msg = msg.to_ascii_lowercase();
                        msg.contains("invalid token") || msg.contains("permission denied")
                    })
            }
            _ => false,
        }
    }
}

pub(super) fn token_client(address: &str, token: &str) -> Result<VaultClient> {
    let settings = VaultClientSettingsBuilder::default()
        .address(address)
        .token(token)
        .build()
        .context("Failed to build Vault client settings")?;
    VaultClient::new(settings).context("Failed to create Vault client")
}
