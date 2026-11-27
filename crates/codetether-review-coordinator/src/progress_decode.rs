//! Copy only finite verifier metadata; a verifier terminal label is not a commit.
use codetether_review_progress::{Counts, ReviewStage, Update};
use serde_json::Value;
pub(super) fn decode(value: &Value) -> Option<(u64, Update)> {
    let envelope = value.get("verifier_progress")?;
    if envelope.get("version")?.as_u64()? != 1 {
        return None;
    }
    let progress = envelope.get("progress")?;
    if progress.get("heartbeat")?.as_bool()? {
        return None;
    }
    let sequence = progress.get("sequence")?.as_u64()?;
    let stage: ReviewStage = serde_json::from_value(progress.get("stage")?.clone()).ok()?;
    let stage = if stage.is_terminal() {
        ReviewStage::RequirementResult
    } else {
        stage
    };
    if !matches!(
        stage,
        ReviewStage::ProviderResolution
            | ReviewStage::ReviewStarted
            | ReviewStage::RequirementStarted
            | ReviewStage::ToolStarted
            | ReviewStage::ToolFinished
            | ReviewStage::RequirementResult
    ) {
        return None;
    }
    let tool = serde_json::from_value(progress.get("tool")?.clone()).ok()?;
    let counts: Counts = serde_json::from_value(progress.get("counts")?.clone()).ok()?;
    Some((
        sequence,
        Update {
            stage,
            tool,
            counts,
        },
    ))
}
