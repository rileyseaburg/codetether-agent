//! Construct a [`SecretsManager`] backed by an externally rotated token file.

use crate::{
    SecretsManager, VaultConfig,
    token_file::{TokenFileAuth, read_token},
};
use anyhow::Result;
use std::sync::Arc;

impl SecretsManager {
    /// Connect with a token file that is re-read when Vault rejects the token.
    pub(crate) async fn from_token_file(
        auth: TokenFileAuth,
        mount: Option<String>,
        path: Option<String>,
    ) -> Result<Self> {
        let token = read_token(&auth.path).await?;
        let mut manager = Self::new(&VaultConfig {
            address: auth.address.clone(),
            token,
            mount,
            path,
        })
        .await?;
        tracing::info!(token_file = %auth.path.display(), "Vault token loaded from file");
        manager.token_file = Some(Arc::new(auth));
        Ok(manager)
    }
}
