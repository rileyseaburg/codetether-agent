use super::{default_public_paths, load_token};
use crate::oidc::{OidcDpopConfig, OidcDpopVerifier};
use std::{collections::HashSet, sync::Arc};

/// Shared authentication state for the HTTP server.
///
/// # Examples
///
/// ```rust
/// use codetether_http_auth::AuthState;
///
/// let state = AuthState::with_token("example-token");
///
/// assert_eq!(state.token(), "example-token");
/// assert!(state.is_public_path("/health"));
/// ```
#[derive(Debug, Clone)]
pub struct AuthState {
    token: Arc<String>,
    public_paths: Arc<HashSet<String>>,
    oidc_verifier: Option<Arc<OidcDpopVerifier>>,
}

impl AuthState {
    /// Build auth state from environment variables.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use codetether_http_auth::AuthState;
    ///
    /// # unsafe {
    /// std::env::set_var("CODETETHER_AUTH_TOKEN", "example-token");
    /// # }
    /// let state = AuthState::from_env();
    ///
    /// assert_eq!(state.token(), "example-token");
    /// ```
    pub fn from_env() -> Self {
        let token = load_token();
        let oidc_verifier = OidcDpopConfig::from_env().map(|cfg| {
            tracing::info!(
                issuer = %cfg.issuer,
                audience = %cfg.audience,
                origin = %cfg.external_origin,
                "Enabled Keycloak OIDC + DPoP authentication"
            );
            Arc::new(OidcDpopVerifier::new(cfg))
        });
        Self {
            token: Arc::new(token),
            public_paths: Arc::new(default_public_paths()),
            oidc_verifier,
        }
    }

    /// Build auth state with an explicit token.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use codetether_http_auth::AuthState;
    ///
    /// let state = AuthState::with_token("example-token");
    /// assert_eq!(state.token(), "example-token");
    /// ```
    pub fn with_token(token: impl Into<String>) -> Self {
        Self {
            token: Arc::new(token.into()),
            public_paths: Arc::new(default_public_paths()),
            oidc_verifier: None,
        }
    }

    /// Attach a Keycloak OIDC + DPoP verifier to this auth state.
    pub fn with_oidc_verifier(mut self, verifier: OidcDpopVerifier) -> Self {
        self.oidc_verifier = Some(Arc::new(verifier));
        self
    }

    /// Return the configured OIDC + DPoP verifier, if enabled.
    pub fn oidc_verifier(&self) -> Option<&OidcDpopVerifier> {
        self.oidc_verifier.as_deref()
    }

    /// Return the active bearer token.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use codetether_http_auth::AuthState;
    ///
    /// # unsafe {
    /// std::env::set_var("CODETETHER_AUTH_TOKEN", "example-token");
    /// # }
    /// let state = AuthState::from_env();
    ///
    /// assert_eq!(state.token(), "example-token");
    /// ```
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Return whether a request path is exempt from authentication.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use codetether_http_auth::AuthState;
    ///
    /// let state = AuthState::with_token("example-token");
    ///
    /// assert!(state.is_public_path("/health"));
    /// assert!(!state.is_public_path("/secure"));
    /// ```
    pub fn is_public_path(&self, path: &str) -> bool {
        self.public_paths.contains(path)
    }
}
