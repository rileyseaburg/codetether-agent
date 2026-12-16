//! Health and compatibility metadata route groups.
use crate::{health, ios_auth, metadata};
use axum::{Router, routing::get};

/// Build the basic process-health and iOS Universal Link routes.
/// # Returns
/// A route group whose authentication exemption remains caller policy.
/// # Examples
/// ```
/// let routes = codetether_server_status::health_routes::<()>();
/// ```
pub fn health_routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/health", get(health::health))
        .route(
            "/.well-known/apple-app-site-association",
            get(ios_auth::apple_app_site_association),
        )
        .route("/ios/auth/callback", get(ios_auth::ios_auth_callback))
}

/// Build provider-name and built-in-agent discovery routes.
/// # Returns
/// Compatibility metadata routes to merge under the server's middleware.
/// # Examples
/// ```
/// let routes = codetether_server_status::discovery_routes::<()>();
/// ```
pub fn discovery_routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/api/provider", get(metadata::list_providers))
        .route("/api/agent", get(metadata::list_agents))
}
