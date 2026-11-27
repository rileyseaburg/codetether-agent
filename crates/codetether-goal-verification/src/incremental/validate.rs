//! Fail-closed coverage and fresh applicability checks after model execution.
use super::{CoverageReport, EvidenceUse, NodeVerdict, PreparedReview, RequirementKind, VERSION};
use anyhow::{Result, ensure};
use codetether_goal_core::Task;
use std::collections::BTreeSet;
impl PreparedReview {
    /// Validate exact coverage and recheck each selected receipt against current inputs.
    /// # Errors
    /// Refuses malformed/extra/missing/duplicate/stale decisions, proof promotion,
    /// unsupported versions and expired/changed/unoffered receipts. A returned
    /// report remains advisory: it is not a durable task-completion transition.
    pub async fn validate(&self, task: &Task, raw: &str) -> Result<CoverageReport> {
        self.check_task(task)?;
        ensure!(raw.len() <= 65_536, "REVIEW_COVERAGE_RESULT_TOO_LARGE");
        let report: CoverageReport = serde_json::from_str(raw)?;
        ensure!(
            report.version == VERSION && report.plan_digest == self.plan.digest()?,
            "REVIEW_COVERAGE_VERSION_OR_PLAN"
        );
        ensure!(
            report.decisions.len() == self.plan.requirements.len(),
            "REVIEW_COVERAGE_MISSING"
        );
        let mut seen = BTreeSet::new();
        for decision in &report.decisions {
            ensure!(seen.insert(&decision.id), "REVIEW_COVERAGE_DUPLICATE");
            let node = self
                .plan
                .requirements
                .iter()
                .find(|n| n.id == decision.id)
                .ok_or_else(|| anyhow::anyhow!("REVIEW_COVERAGE_UNKNOWN"))?;
            ensure!(
                decision.text_digest == node.text_digest()
                    && !decision.findings.trim().is_empty()
                    && decision.findings.len() <= 8192,
                "REVIEW_COVERAGE_NODE_INVALID"
            );
            if decision.verdict == NodeVerdict::Pass {
                ensure!(
                    decision.proof_level == Some(node.proof_level)
                        && !matches!(decision.evidence, EvidenceUse::NotObserved),
                    "REVIEW_COVERAGE_PROOF_MISMATCH"
                );
            }
            match &decision.evidence {
                EvidenceUse::Receipt { bundle } => {
                    ensure!(
                        node.kind == RequirementKind::Requirement
                            && self
                                .candidates
                                .get(&node.id)
                                .is_some_and(|c| c.bundle == *bundle),
                        "REVIEW_RECEIPT_NOT_OFFERED"
                    );
                    let proof = self.provider.recheck(node, bundle).await?;
                    ensure!(
                        decision.proof_level == Some(proof) && proof == node.proof_level,
                        "REVIEW_RECEIPT_PROOF_MISMATCH"
                    );
                }
                EvidenceUse::Fresh | EvidenceUse::NotObserved => {}
            }
        }
        Ok(report)
    }
}

// Shadow execution retains the ordinary fresh review as the sole authority.
// Coverage validation alone never appends a task or goal event.
