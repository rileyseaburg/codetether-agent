//! The advertised Codex client version must satisfy the newest gated model.

use super::{CHATGPT_CODEX_CLIENT_VERSION, GPT_6_3_ASTRA_MIN_CLIENT_VERSION};
use crate::websocket::build_responses_ws_request_with_base_url_and_account_id;

fn numeric(version: &str) -> Vec<u32> {
    version
        .split('.')
        .map(|part| part.parse().expect("version parts are numeric"))
        .collect()
}

#[test]
fn pinned_version_satisfies_gpt_6_3_astra_minimum() {
    assert!(
        numeric(CHATGPT_CODEX_CLIENT_VERSION) >= numeric(GPT_6_3_ASTRA_MIN_CLIENT_VERSION),
        "pinned {CHATGPT_CODEX_CLIENT_VERSION} is below {GPT_6_3_ASTRA_MIN_CLIENT_VERSION}"
    );
}

#[test]
fn pinned_version_is_the_latest_stable_release_shipping_the_model() {
    assert_eq!(CHATGPT_CODEX_CLIENT_VERSION, "0.177.3");
}

#[test]
fn websocket_handshake_advertises_the_pinned_version() {
    let request = build_responses_ws_request_with_base_url_and_account_id(
        "wss://example.com/v1/responses",
        "test-token",
        Some("org_123"),
    )
    .expect("request should build");
    let version = request
        .headers()
        .get("version")
        .and_then(|value| value.to_str().ok());
    assert_eq!(version, Some(CHATGPT_CODEX_CLIENT_VERSION));
}
