use super::util::{constant_time_eq, provided_token};
use super::{AuthState, extract_unverified_jwt_claims};
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    middleware::Next,
    response::Response,
};

fn dpop_authorization(request: &Request<Body>) -> Option<&str> {
    let raw = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())?;
    let (scheme, token) = raw.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("DPoP") {
        let trimmed = token.trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

/// Axum middleware layer that enforces authentication on every request
/// except public paths. Supports:
/// - Zero-trust Keycloak OIDC + RFC 9449 DPoP (`Authorization: DPoP <jwt>` + `DPoP: <proof>`)
/// - Static Bearer / query token for existing service clients
///
/// # Examples
///
/// ```rust
/// # tokio::runtime::Runtime::new().unwrap().block_on(async {
/// use axum::{
///     Router,
///     body::Body,
///     http::{Request, StatusCode},
///     middleware,
///     routing::get,
/// };
/// use codetether_http_auth::{AuthState, require_auth};
/// use tower::ServiceExt;
///
/// let app = Router::new()
///     .route("/secure", get(|| async { "ok" }))
///     .layer(middleware::from_fn(require_auth))
///     .layer(axum::Extension(AuthState::with_token("example-token")));
///
/// let response = app
///     .oneshot(
///         Request::builder()
///             .uri("/secure")
///             .header("authorization", "Bearer example-token")
///             .body(Body::empty())
///             .expect("request"),
///     )
///     .await
///     .expect("response");
///
/// assert_eq!(response.status(), StatusCode::OK);
/// # });
/// ```
pub async fn require_auth(mut request: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    let path = request.uri().path().to_string();
    let auth_state = request
        .extensions()
        .get::<AuthState>()
        .cloned()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    if auth_state.is_public_path(&path) {
        return Ok(next.run(request).await);
    }

    // Zero-trust Keycloak OIDC + RFC 9449 DPoP path (never falls back to static token).
    if let Some(access_token) = dpop_authorization(&request).map(ToString::to_string) {
        let verifier = auth_state.oidc_verifier().ok_or(StatusCode::UNAUTHORIZED)?;
        let dpop_proof = request
            .headers()
            .get("dpop")
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?
            .to_string();
        let method = request.method().as_str().to_string();
        match verifier
            .verify(&access_token, &dpop_proof, &method, &path)
            .await
        {
            Ok(claims) => {
                request.extensions_mut().insert(claims);
                return Ok(next.run(request).await);
            }
            Err(reason) => {
                tracing::warn!(reason = %reason, path = %path, "Rejected DPoP authentication");
                return Err(StatusCode::UNAUTHORIZED);
            }
        }
    }

    // Legacy static Bearer / query token path for service clients.
    let provided_token = provided_token(&request).ok_or(StatusCode::UNAUTHORIZED)?;
    if !constant_time_eq(provided_token.as_bytes(), auth_state.token().as_bytes()) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if let Some(claims) = extract_unverified_jwt_claims(provided_token.as_ref()) {
        request.extensions_mut().insert(claims);
    }
    Ok(next.run(request).await)
}
