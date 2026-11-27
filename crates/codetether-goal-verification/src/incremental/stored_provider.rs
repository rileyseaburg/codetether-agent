//! Async lookup and exact-reference recheck without filesystem work on Tokio workers.
use super::{Candidate, ReceiptProvider, Requirement, RequirementKind, StoredReceipts};
use anyhow::{Result, anyhow, ensure};
use codetether_review_evidence::ProofLevel;

impl StoredReceipts {
    async fn load(&self, requirement: &Requirement) -> Result<Option<Candidate>> {
        if requirement.kind != RequirementKind::Requirement {
            return Ok(None);
        }
        let owner = self.clone();
        let requirement = requirement.clone();
        tokio::task::spawn_blocking(move || owner.read_candidate(&requirement)).await?
    }
}

#[async_trait::async_trait]
impl ReceiptProvider for StoredReceipts {
    async fn candidate(&self, requirement: &Requirement) -> Result<Option<Candidate>> {
        self.load(requirement).await
    }

    async fn recheck(&self, requirement: &Requirement, bundle: &str) -> Result<ProofLevel> {
        ensure!(
            requirement.kind == RequirementKind::Requirement,
            "REVIEW_RECEIPT_FRESH_JUDGMENT_REQUIRED"
        );
        let reference = self
            .receipts
            .get(&requirement.id)
            .ok_or_else(|| anyhow!("REVIEW_RECEIPT_NOT_OFFERED"))?;
        ensure!(
            bundle == reference.bundle.hex(),
            "REVIEW_RECEIPT_NOT_OFFERED"
        );
        let candidate = self
            .load(requirement)
            .await?
            .ok_or_else(|| anyhow!("REVIEW_RECEIPT_NO_LONGER_APPLICABLE"))?;
        ensure!(
            candidate.bundle == bundle
                && candidate.observation.required_level == requirement.proof_level
                && candidate.observation.observed_level == requirement.proof_level,
            "REVIEW_RECEIPT_CATEGORY_MISMATCH"
        );
        Ok(candidate.observation.observed_level)
    }
}

// Recheck opens and validates again; it never trusts the candidate's earlier
// acceptance or a model-selected execution identity, namespace or trust key.
