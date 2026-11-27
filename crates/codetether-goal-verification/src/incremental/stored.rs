//! Concrete signed-bundle lookup for the opt-in shadow review path.
use super::{ReceiptContext, StoredReceipt};
use codetether_review_evidence::{ArtifactStore, ReusePolicy, TrustAnchor};
use std::{collections::BTreeMap, sync::Arc};

/// Owner-configured stored receipts implementing [`super::ReceiptProvider`].
/// # Examples
/// Construct with `StoredReceipts::new`, wrap in `Arc`, then pass it to
/// `PreparedReview::new`. This neither signs evidence nor activates reuse.
/// Each lookup and final recheck verifies the signed bundle and current files;
/// the enclosing coordinator remains responsible for the final input fence.
#[derive(Clone)]
pub struct StoredReceipts {
    pub(super) context: ReceiptContext,
    pub(super) store: Arc<ArtifactStore>,
    pub(super) trust: TrustAnchor,
    pub(super) policy: ReusePolicy,
    pub(super) receipts: BTreeMap<String, StoredReceipt>,
}

// No private signing material, process environment lookup, ambient receipt
// discovery, mutable receipt registry or task-completion authority lives here.
