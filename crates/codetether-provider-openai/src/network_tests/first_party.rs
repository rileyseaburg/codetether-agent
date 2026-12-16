//! First-party OpenAI listing: the live `/models` reply only filters the curated catalog.

use super::*;

const LIVE: &str = r#"{"data":[{"id":"text-embedding-3-small"},{"id":"gpt-4o"},{"id":"whisper-1"},{"id":"gpt-6.3-astra"}]}"#;
const CURATED: [&str; 4] = ["gpt-6.3-astra", "gpt-4o", "gpt-4o-mini", "o1"];

async fn listed_ids(url: &str, key: Option<&str>) -> Vec<String> {
    OpenAIProvider::with_base_url_optional_key(key.map(str::to_string), url.to_string(), "openai")
        .unwrap()
        .list_models()
        .await
        .unwrap()
        .into_iter()
        .map(|model| model.id)
        .collect()
}

#[tokio::test]
async fn live_listing_filters_the_curated_catalog_keeping_curated_order() {
    let (url, server) = serve(vec![reply(200, "application/json", LIVE.to_string())]);
    let ids = listed_ids(&url, Some("test-key")).await;
    assert_eq!(ids, ["gpt-6.3-astra", "gpt-4o"]);
    assert_eq!(server.join().unwrap().len(), 1);
}

#[tokio::test]
async fn failed_live_listing_keeps_the_curated_catalog() {
    let (url, server) = serve(vec![reply(500, "application/json", "{}".to_string())]);
    let ids = listed_ids(&url, Some("test-key")).await;
    assert_eq!(ids, CURATED);
    server.join().unwrap();
}

#[tokio::test]
async fn missing_api_key_skips_discovery() {
    let (url, server) = serve(vec![]);
    let ids = listed_ids(&url, None).await;
    assert_eq!(ids, CURATED);
    assert!(server.join().unwrap().is_empty());
}
