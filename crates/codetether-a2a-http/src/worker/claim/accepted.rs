//! Record attribution only after a claim clears the pre-execution check.
use super::*;
pub(super) fn record(
    claim: TaskClaimResponse,
    task_id: &str,
    timeline: &mut task_timeline::TaskTimeline,
) -> ClaimedTaskData {
    let provider_keys = claim.provider_keys.clone();
    let claim_provenance = claim.into_provenance();
    timeline.checkpoint_with_detail(
        task_timeline::TaskCheckpoint::Claimed,
        Some(format!(
            "run_id={:?} attempt_id={:?}",
            claim_provenance.run_id, claim_provenance.attempt_id
        )),
    );
    tracing::info!(target: "codetether_agent::a2a::worker::task_claim", task_id, run_id = ?claim_provenance.run_id, attempt_id = ?claim_provenance.attempt_id, "Claimed task");
    ClaimedTaskData {
        claim_provenance,
        provider_keys,
    }
}
