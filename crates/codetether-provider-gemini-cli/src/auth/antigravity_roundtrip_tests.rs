//! Mocked-local code exchange, persistence, and next-process token refresh.
use super::{AntigravityOAuthClient, load_from_file, refresh, save_to_file, test_http};

#[tokio::test]
async fn antigravity_exchange_reload_and_refresh_retain_one_application() {
    let (endpoint, server) = test_http::serve(vec![
        r#"{"access_token":"first-token","refresh_token":"refresh-grant","expires_in":0}"#,
        r#"{"access_token":"renewed-token","expires_in":3600}"#,
    ])
    .await;
    let client = AntigravityOAuthClient::new("fixture-client", "fixture-secret").unwrap();
    let url = client
        .authorization_url("verifier-value", "state-value")
        .unwrap();
    assert!(url.contains("client_id=fixture-client"));
    let creds = client
        .exchange_at(&endpoint, "approved-code", "verifier-value")
        .await
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("oauth.json");
    save_to_file(&path, &creds).unwrap();
    drop(client);
    let mut reloaded = load_from_file(&path).unwrap();
    let token = refresh::refresh_access_token(&reqwest::Client::new(), &endpoint, &mut reloaded)
        .await
        .unwrap();
    assert_eq!(token, "renewed-token");
    let requests = server.await.unwrap();
    assert!(requests[0].contains("grant_type=authorization_code"));
    assert!(requests[0].contains("code_verifier=verifier-value"));
    assert!(requests[1].contains("grant_type=refresh_token"));
    assert!(requests[1].contains("refresh_token=refresh-grant"));
    for request in requests {
        assert!(request.contains("client_id=fixture-client"));
        assert!(request.contains("client_secret=fixture-secret"));
    }
}
