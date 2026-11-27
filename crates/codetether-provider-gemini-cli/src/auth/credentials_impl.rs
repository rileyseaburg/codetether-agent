//! Credential construction, token presence checks, and non-disclosing formatting.
use super::GeminiCliCredentials;

impl GeminiCliCredentials {
    /// Construct credentials carrying only a bearer access token.
    pub fn from_access_token(token: impl Into<String>) -> Self {
        Self {
            access_token: Some(token.into()),
            ..Self::default()
        }
    }
    /// Return `true` when at least an access token or refresh token is present.
    pub fn has_usable_token(&self) -> bool {
        self.access_token
            .as_deref()
            .is_some_and(|t| !t.trim().is_empty())
            || self
                .refresh_token
                .as_deref()
                .is_some_and(|t| !t.trim().is_empty())
    }
}

impl std::fmt::Debug for GeminiCliCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeminiCliCredentials")
            .field("has_access_token", &self.access_token.is_some())
            .field("has_refresh_token", &self.refresh_token.is_some())
            .field("expiry_date", &self.expiry_date)
            .field("project_id", &self.project_id)
            .finish()
    }
}
