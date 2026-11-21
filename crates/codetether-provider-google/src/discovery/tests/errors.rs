//! Discovery failures must not masquerade as a successful static catalog.
use super::*;

#[tokio::test]
async fn rejects_auth_and_malformed_responses() {
    for (status, body) in [(403, "{}"), (200, "not json")] {
        let (url, server) = server::serve(vec![(status, body.into())]).await;
        assert!(provider().discover_models(&url).await.is_err());
        server.await.unwrap();
    }
}

#[tokio::test]
async fn rejects_repeated_page_tokens() {
    let page = json!({"models": [], "nextPageToken": "same"}).to_string();
    let (url, server) = server::serve(vec![(200, page.clone()), (200, page)]).await;
    let error = provider().discover_models(&url).await.unwrap_err();
    assert!(error.to_string().contains("repeated a page token"));
    server.await.unwrap();
}

#[tokio::test]
async fn empty_key_fails_before_network() {
    let mut provider = provider();
    provider.api_key.clear();
    assert_eq!(
        provider.list_models().await.unwrap_err().to_string(),
        "Google API key is empty"
    );
}
