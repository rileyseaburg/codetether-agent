//! Read existing worker-run pages without granting execution authority.
use super::Request;
use crate::worker::completion::ReleaseTarget;
/// Find cancellation for the independently known current execution.
/// # Arguments
/// `target` supplies the authenticated worker transport. `task`, `run` and
/// `attempt` must come from the successful claim, never from discovery itself.
/// # Returns
/// A bound cancellation request, or `None` after a complete search.
/// # Errors
/// Rejects transport failures, malformed pages, stale generations and excessive
/// pagination. Discovery never acknowledges or terminates any execution.
/// # Examples
/// ```no_run
/// # async fn example(target: codetether_a2a_http::worker::completion::ReleaseTarget<'_>) -> anyhow::Result<()> {
/// let request = codetether_a2a_http::worker::cancellation::discover(target, "task", "run", 2).await?;
/// # Ok(()) }
/// ```
pub async fn discover(
    target: ReleaseTarget<'_>,
    task: &str,
    run: &str,
    attempt: u32,
) -> anyhow::Result<Option<Request>> {
    let mut seen = std::collections::HashSet::new();
    let mut cursor = String::new();
    for _ in 0..1024 {
        let page = super::discovery_page::fetch(&target, &cursor).await?;
        let rows = page
            .get("runs")
            .and_then(|v| v.as_array())
            .filter(|v| v.len() <= 100)
            .ok_or_else(|| anyhow::anyhow!("Invalid worker runs page"))?;
        let matches: Vec<_> = rows
            .iter()
            .filter(|row| row.get("task_id").and_then(|v| v.as_str()) == Some(task))
            .collect();
        anyhow::ensure!(matches.len() <= 1, "Ambiguous worker run");
        if let Some(row) = matches.first() {
            anyhow::ensure!(
                row.get("run_id").and_then(|v| v.as_str()) == Some(run)
                    && row.get("resume_attempt").and_then(|v| v.as_u64())
                        == Some(u64::from(attempt)),
                "Worker execution changed"
            );
            return Request::from_run(row, task, run, attempt).map_err(anyhow::Error::msg);
        }
        match page.get("next_cursor") {
            Some(serde_json::Value::Null) => return Ok(None),
            Some(serde_json::Value::String(next))
                if !next.is_empty()
                    && next.len() <= 1024
                    && !next.chars().any(char::is_control)
                    && !rows.is_empty() =>
            {
                anyhow::ensure!(seen.insert(next.clone()), "Repeated worker runs cursor");
                cursor = next.clone();
            }
            _ => anyhow::bail!("Invalid worker runs cursor"),
        }
    }
    anyhow::bail!("Worker runs page limit exceeded")
}
