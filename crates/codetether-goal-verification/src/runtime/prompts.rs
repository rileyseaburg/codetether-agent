//! Select one matched verifier charter/result contract, never concatenate policies.
use super::Host;
use crate::{VerificationRequest, incremental::PreparedReview};
use anyhow::{Context, Result, ensure};
use codetether_goal_core::GoalStatus;
use std::path::Path;

pub(super) fn build<H: Host>(
    workspace: &Path,
    model: &str,
    request: &VerificationRequest,
    coverage: Option<&PreparedReview>,
) -> Result<(String, String)> {
    match coverage {
        None => Ok((
            H::system_prompt(workspace, model, request.claimed),
            crate::user_prompt(request),
        )),
        Some(prepared) => {
            ensure!(
                request.claimed == GoalStatus::Complete,
                "REVIEW_COVERAGE_COMPLETION_ONLY"
            );
            let system =
                H::receipt_prompt(workspace, model).context("REVIEW_RECEIPT_POLICY_UNSUPPORTED")?;
            let user = serde_json::to_string(&serde_json::json!({
                "objective": request.objective,
                "success_criteria": request.success_criteria,
                "forbidden": request.forbidden,
                "evidence": request.evidence,
                "coverage": serde_json::from_str::<serde_json::Value>(&prepared.prompt()?)?,
            }))?;
            ensure!(user.len() <= 2_097_152, "REVIEW_COVERAGE_CONTEXT_TOO_LARGE");
            Ok((system, user))
        }
    }
}
