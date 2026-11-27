//! Rebuild expectations from owner inputs, then authenticate actual stored bytes.
use super::{Candidate, Requirement, StoredReceipts};
use anyhow::{Result, anyhow};
use codetether_review_evidence::{Digest, Fingerprint, ReceiptBundle, ReuseDecision, ReuseRequest};
use std::time::{SystemTime, UNIX_EPOCH};

impl StoredReceipts {
    pub(super) fn read_candidate(&self, requirement: &Requirement) -> Result<Option<Candidate>> {
        let Some(reference) = self.receipts.get(&requirement.id) else {
            return Ok(None);
        };
        let text = Digest::of(requirement.text.as_bytes());
        let context = &self.context;
        let binding = Fingerprint::new(
            text,
            &context.manifest,
            &context.environment,
            &context.toolchain,
            &context.policy,
        )?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| anyhow!("REVIEW_RECEIPT_CLOCK_INVALID"))?
            .as_secs();
        let expected = ReuseRequest {
            requirement_id: &requirement.id,
            required_text_digest: text,
            binding: &binding,
            manifest: &context.manifest,
            namespace: &context.namespace,
            execution_id: &reference.execution_id,
            required_level: requirement.proof_level,
            now,
        };
        let bundle = ReceiptBundle::open(&self.store, reference.bundle)?;
        let decision = bundle.validate(&expected, &self.trust, &self.store, &self.policy);
        match decision {
            ReuseDecision::Reusable { observed_level }
                if observed_level == requirement.proof_level =>
            {
                let observation = bundle.read_observation(&self.store)?;
                Ok(Some(Candidate {
                    bundle: reference.bundle.hex(),
                    observation,
                }))
            }
            ReuseDecision::Reusable { .. } | ReuseDecision::FreshRequired(_) => Ok(None),
        }
    }
}

// Missing/corrupt storage raises an error. Inapplicable evidence is a miss,
// never an inferred rejection or approval of the original task. In particular,
// explicit policy substitutions cannot promote a coverage node's proof level.
