//! Allowlisted verifier metadata presentation; never a completion decision.
use serde_json::Value;
pub(super) fn status(metadata: &Value) -> Option<String> {
    let envelope = metadata.get("verifier_progress")?;
    if envelope.get("version")?.as_u64()? != 1 {
        return None;
    }
    let progress = envelope.get("progress")?;
    let stage = match progress.get("stage")?.as_str()? {
        "admitted" => "admitted",
        "queued" => "queued",
        "snapshot" => "capturing inputs",
        "provider_resolution" => "resolving provider",
        "review_started" => "checking evidence",
        "requirement_started" => "checking requirement",
        "tool_started" => "running tool",
        "tool_finished" => "processing tool result",
        "requirement_result" => "recording requirement result",
        "finalizing" => "finalizing review",
        "passed" => "reviewer accepted (awaiting task state)",
        "failed" => "reviewer found unmet requirements",
        "unavailable" => "reviewer unavailable",
        "cancelled" => "cancelled",
        "stale" => "inputs changed",
        _ => return None,
    };
    let elapsed = progress.get("elapsed_ms")?.as_u64()? / 1000;
    let counts = progress.get("counts")?;
    let started = counts.get("tools_started")?.as_u64()?;
    let finished = counts.get("tools_finished")?.as_u64()?;
    Some(format!(
        "Review: {stage} • {elapsed}s • tools: {finished} returned, {started} started"
    ))
}
