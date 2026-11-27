//! Tests for Antigravity OAuth URL generation.
use super::antigravity_url::authorization_url_with_client;

#[test]
fn builds_antigravity_authorization_url() {
    let oauth = crate::config::OAuthClient {
        id: "fixture-client".into(),
        secret: "fixture-secret".into(),
    };
    let url = authorization_url_with_client(&oauth, "verifier-value", "state-value").unwrap();
    let parsed = reqwest::Url::parse(&url).unwrap();
    let pairs: std::collections::HashMap<_, _> = parsed.query_pairs().collect();
    assert_eq!(pairs.get("client_id").unwrap().as_ref(), "fixture-client");
    assert_eq!(
        pairs.get("redirect_uri").unwrap().as_ref(),
        "https://antigravity.google/oauth-callback"
    );
    assert_eq!(pairs.get("code_challenge_method").unwrap().as_ref(), "S256");
    assert_eq!(pairs.get("access_type").unwrap().as_ref(), "offline");
    assert_eq!(pairs.get("state").unwrap().as_ref(), "state-value");
}
