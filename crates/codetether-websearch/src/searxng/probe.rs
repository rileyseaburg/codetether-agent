//! Concurrent HTTP `/config` verification for candidate SearXNG endpoints.
use serde_json::Value;
use std::time::Duration;
use tokio::task::JoinSet;

const PROBE_TIMEOUT: Duration = Duration::from_millis(800);

/// Verify that a `GET /config` response belongs to a JSON-enabled SearXNG instance.
pub(crate) fn is_searxng_config(status: u16, body: &str) -> bool {
    if !(200..=299).contains(&status) {
        return false;
    }
    let Ok(json) = serde_json::from_str::<Value>(body) else {
        return false;
    };
    let has_engines = json.get("engines").is_some_and(Value::is_array);
    let has_categories = json.get("categories").is_some_and(Value::is_array);
    if !has_engines || !has_categories {
        return false;
    }
    match json.get("formats").and_then(Value::as_array) {
        Some(formats) => formats.iter().any(|f| f.as_str() == Some("json")),
        None => true,
    }
}

/// Probe candidate base URLs concurrently and return the first valid SearXNG URL.
pub(crate) async fn probe_first(
    client: &reqwest::Client,
    candidates: Vec<String>,
) -> Option<String> {
    let mut tasks = JoinSet::new();
    for base in candidates {
        let client = client.clone();
        tasks.spawn(async move { probe_one(&client, &base).await });
    }
    while let Some(joined) = tasks.join_next().await {
        if let Ok(Some(found)) = joined {
            tasks.abort_all();
            return Some(found);
        }
    }
    None
}

async fn probe_one(client: &reqwest::Client, base: &str) -> Option<String> {
    let trimmed = base.trim_end_matches('/');
    let url = format!("{trimmed}/config");
    let response = client
        .get(&url)
        .timeout(PROBE_TIMEOUT)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .ok()?;
    let status = response.status().as_u16();
    let body = response.text().await.ok()?;
    is_searxng_config(status, &body).then(|| trimmed.to_string())
}
