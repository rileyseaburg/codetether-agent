//! Convert a token exchange response into durable, refreshable credentials.
use super::GeminiCliCredentials;
use crate::config::OAuthClient;
use anyhow::{Result, ensure};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct ExchangeResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
    token_type: Option<String>,
    scope: Option<String>,
}

impl ExchangeResponse {
    pub(super) fn credentials(self, oauth: &OAuthClient) -> Result<GeminiCliCredentials> {
        ensure!(
            !self.access_token.trim().is_empty(),
            "Antigravity returned an empty access token"
        );
        Ok(GeminiCliCredentials {
            access_token: Some(self.access_token),
            refresh_token: self.refresh_token,
            expiry_date: self
                .expires_in
                .map(|s| super::refresh::now_millis().saturating_add(s.saturating_mul(1000))),
            token_type: self.token_type,
            scope: self.scope,
            client_id: Some(oauth.id.clone()),
            client_secret: Some(oauth.secret.clone()),
            ..Default::default()
        })
    }
}
