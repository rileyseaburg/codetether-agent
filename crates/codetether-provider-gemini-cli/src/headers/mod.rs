//! HTTP header construction matching `google-gemini/gemini-cli`.
use anyhow::{Context, Result};
use reqwest::header::{
    AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, USER_AGENT,
};

mod custom;
mod surface;
mod user_agent;

pub use custom::parse_custom_headers;
pub use surface::{SURFACE_NOT_SET, determine_surface};
pub use user_agent::build_user_agent;
#[cfg(test)]
pub(crate) use user_agent::format_user_agent;

/// Build Code Assist request headers for an authenticated request.
///
/// Includes `Authorization: Bearer ...`, `Content-Type: application/json`,
/// `User-Agent` matching `gemini-cli`, and any `GEMINI_CLI_CUSTOM_HEADERS`.
///
/// # Errors
/// Returns an error if the token or header value is not a valid HTTP header.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::headers::build_headers;
///
/// let map = build_headers("ya29.test", "gemini-2.5-pro").unwrap();
/// assert_eq!(map["authorization"], "Bearer ya29.test");
/// assert_eq!(map["content-type"], "application/json");
/// ```
pub fn build_headers(access_token: &str, model: &str) -> Result<HeaderMap> {
    let mut map = HeaderMap::new();
    let bearer = HeaderValue::from_str(&format!("Bearer {access_token}"))
        .context("Invalid access token for Authorization header")?;
    map.insert(AUTHORIZATION, bearer);
    map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    let ua = build_user_agent(model);
    let ua_val = HeaderValue::from_str(&ua).context("Invalid User-Agent header value")?;
    map.insert(USER_AGENT, ua_val);

    if let Ok(raw) = std::env::var("GEMINI_CLI_CUSTOM_HEADERS") {
        for (k, v) in parse_custom_headers(&raw) {
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(&v),
            ) {
                map.insert(name, val);
            }
        }
    }
    Ok(map)
}
