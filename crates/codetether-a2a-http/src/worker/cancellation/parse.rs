//! Validate discovery against the execution actually owned by the caller.
use super::Request;
impl Request {
    /// Extract a cancellation from a heartbeat or worker-run discovery row.
    /// # Arguments
    /// `row` is a server response. The remaining arguments identify the caller's
    /// current task, run and resume generation, independently of that response.
    /// # Returns
    /// `None` for absent/null cancellation data, otherwise the bound request.
    /// # Errors
    /// Rejects malformed identities, changed task/run IDs and stale generations.
    /// # Examples
    /// See [Request] for a complete discovery example.
    pub fn from_run(
        row: &serde_json::Value,
        task: &str,
        run: &str,
        attempt: u32,
    ) -> Result<Option<Self>, &'static str> {
        let object = row.as_object().ok_or("invalid worker run")?;
        let Some(value) = object.get("cancellation_request").filter(|v| !v.is_null()) else {
            return Ok(None);
        };
        if !identifier(task, 1024)
            || !identifier(run, 1024)
            || object.get("task_id").and_then(|v| v.as_str()) != Some(task)
            || object.get("run_id").and_then(|v| v.as_str()) != Some(run)
            || object.get("resume_attempt").and_then(|v| v.as_u64()) != Some(u64::from(attempt))
            || value.get("resume_attempt").and_then(|v| v.as_u64()) != Some(u64::from(attempt))
        {
            return Err("cancellation execution mismatch");
        }
        let id = value
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|id| identifier(id, 128))
            .ok_or("invalid cancellation identifier")?;
        Ok(Some(Self {
            id: id.into(),
            task: task.into(),
            run: run.into(),
            attempt,
        }))
    }
}
fn identifier(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}
