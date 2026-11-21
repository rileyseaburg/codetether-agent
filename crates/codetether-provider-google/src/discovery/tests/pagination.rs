//! New IDs, pagination, deduplication, authentication, and filtering.
use super::*;

#[tokio::test]
async fn discovers_new_ids_from_all_pages() {
    // Carbon is a fixture, not evidence of real account access.
    let carbon = model("gemini-4-carbon");
    let mut embedding = model("gemini-embedding-new");
    embedding["supportedGenerationMethods"] = json!(["embedContent"]);
    let first = json!({"models": [carbon.clone(), embedding], "nextPageToken": "next +/&"});
    let second = json!({"models": [carbon, model("gemini-3.8-flash")]});
    let (url, server) =
        server::serve(vec![(200, first.to_string()), (200, second.to_string())]).await;
    let models = provider().discover_models(&url).await.unwrap();
    assert_eq!(
        models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
        ["gemini-3.8-flash", "gemini-4-carbon"]
    );
    assert_eq!(models[1].context_window, 1_000_000);
    assert_eq!(models[1].max_output_tokens, Some(64_000));
    assert_eq!(models[1].name, "New Gemini");
    assert_eq!(models[1].input_cost_per_million, None);
    let requests = server.await.unwrap();
    assert!(requests[0].starts_with("GET /v1beta/models?pageSize=1000 "));
    assert!(requests[1].contains("pageToken=next+%2B%2F%26"));
    for request in requests {
        assert!(request.contains("x-goog-api-key: fixture-key\r\n"));
        assert!(!request.lines().next().unwrap().contains("fixture-key"));
    }
}

#[tokio::test]
async fn empty_response_does_not_invent_builtin_models() {
    let (url, server) = server::serve(vec![(200, "{}".into())]).await;
    assert!(provider().discover_models(&url).await.unwrap().is_empty());
    server.await.unwrap();
}
