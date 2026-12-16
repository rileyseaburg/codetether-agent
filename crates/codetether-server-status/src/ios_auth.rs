//! Apple App Site Association and iOS OIDC Universal Link callback endpoints.

use axum::{
    http::{StatusCode, header},
    response::{Html, IntoResponse},
};

const AASA_JSON: &str = r#"{"applinks":{"details":[{"appIDs":["J9YRM3U37D.run.codetether.ios"],"components":[{"/":"/ios/auth/callback"}]}]},"webcredentials":{"apps":["J9YRM3U37D.run.codetether.ios"]}}"#;

/// Serve the Apple App Site Association file for `run.codetether.ios`.
pub async fn apple_app_site_association() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        AASA_JSON,
    )
}

/// Fallback page if the OIDC Universal Link callback is opened outside the iOS app.
pub async fn ios_auth_callback() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "no-store")],
        Html("<!doctype html><html><head><meta charset=\"utf-8\"><title>CodeTether Sign-In</title></head><body><p>Sign-in complete. You may return to CodeTether.</p></body></html>"),
    )
}
