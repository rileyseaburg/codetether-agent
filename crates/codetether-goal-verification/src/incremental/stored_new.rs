//! Validate owner configuration without opening or trusting candidate bundles.
use super::{ReceiptContext, StoredReceipt, StoredReceipts};
use anyhow::{Result, ensure};
use codetether_review_evidence::{ArtifactStore, DependencyKnowledge, ReusePolicy, TrustAnchor};
use std::{collections::BTreeMap, sync::Arc};

impl StoredReceipts {
    /// Bind receipt lookup to explicit current inputs and public trust material.
    /// # Arguments
    /// All inputs come from the owner. Map keys are original requirement IDs;
    /// references retain the issuer's original execution and bundle identities.
    /// # Returns
    /// An unactivated provider; no receipt is yet considered applicable.
    /// # Errors
    /// Rejects incomplete dependencies, unbounded/blank identities or bad key size.
    /// # Examples
    /// Pass the resulting provider to `PreparedReview::new` for one invocation.
    pub fn new(
        context: ReceiptContext,
        store: Arc<ArtifactStore>,
        trust: TrustAnchor,
        policy: ReusePolicy,
        receipts: BTreeMap<String, StoredReceipt>,
    ) -> Result<Self> {
        ensure!(
            context.manifest.knowledge() == DependencyKnowledge::Complete,
            "REVIEW_RECEIPT_DEPENDENCIES_UNKNOWN"
        );
        for value in [
            &context.environment,
            &context.toolchain,
            &context.policy,
            &context.namespace,
            &trust.issuer.authority,
            &trust.issuer.trust_domain,
        ] {
            ensure!(
                !value.trim().is_empty() && value.len() <= 4096,
                "REVIEW_RECEIPT_CONTEXT_INVALID"
            );
        }
        ensure!(
            trust.public_key.len() == 32 && receipts.len() <= 128,
            "REVIEW_RECEIPT_CONTEXT_INVALID"
        );
        for (id, receipt) in &receipts {
            ensure!(
                !id.trim().is_empty()
                    && id.len() <= 256
                    && !receipt.execution_id.trim().is_empty()
                    && receipt.execution_id.len() <= 4096,
                "REVIEW_RECEIPT_REFERENCE_INVALID"
            );
        }
        Ok(Self {
            context,
            store,
            trust,
            policy,
            receipts,
        })
    }
}

// Selecting a public trust anchor never grants receipt issuance authority.
