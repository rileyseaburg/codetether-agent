//! Bounded authenticated reads of a single worker-runs page.
use crate::worker::completion::ReleaseTarget;
pub(super) async fn fetch(
    target: &ReleaseTarget<'_>,
    cursor: &str,
) -> anyhow::Result<serde_json::Value> {
    let mut url = reqwest::Url::parse(&format!(
        "{}/v1/worker/runs",
        target.server.trim_end_matches('/')
    ))?;
    if !cursor.is_empty() {
        url.query_pairs_mut().append_pair("after", cursor);
    }
    let mut request = target
        .client
        .get(url)
        .timeout(std::time::Duration::from_secs(10));
    if let Some(token) = target.token {
        request = request.bearer_auth(token);
    }
    let mut response = request.send().await?;
    anyhow::ensure!(
        response.status() == reqwest::StatusCode::OK,
        "Worker runs discovery rejected: HTTP {}",
        response.status()
    );
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(
            body.len().saturating_add(chunk.len()) <= 2 * 1024 * 1024,
            "Worker runs response too large"
        );
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|_| anyhow::anyhow!("Invalid worker runs JSON"))
}
