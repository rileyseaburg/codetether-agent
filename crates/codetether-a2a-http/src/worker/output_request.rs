//! Construct signed output requests without guessing missing claim identity.
use super::output::Target;
use anyhow::{Result, ensure};
pub(super) fn build(
    target: &Target,
    output: String,
    event: Option<serde_json::Value>,
) -> Result<reqwest::RequestBuilder> {
    ensure!(
        !target.run_id.is_empty(),
        "task output requires a claimed run ID"
    );
    ensure!(output.len() <= 65536, "task output exceeds 64 KiB");
    ensure!(
        event.as_ref().is_none_or(serde_json::Value::is_object),
        "output event must be an object"
    );
    let payload = serde_json::json!({"worker_id":target.worker_id,"run_id":target.run_id,"output":output,"event":event});
    let resource = super::proof::mutation_resource(&target.task_id, &payload)?;
    let request = target
        .client
        .post(format!(
            "{}/v1/agent/tasks/{}/output",
            target.server.trim_end_matches('/'),
            urlencoding::encode(&target.task_id)
        ))
        .header("X-Worker-ID", &target.worker_id)
        .timeout(std::time::Duration::from_secs(25));
    let mut request =
        super::proof::apply_configured(request, "output", &target.worker_id, &resource)?;
    if let Some(token) = &target.token {
        request = request.bearer_auth(token);
    }
    Ok(request.json(&payload))
}
