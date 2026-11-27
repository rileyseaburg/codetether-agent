//! Explicitly versioned, owner-configured receipt-aware review in shadow mode.
//!
//! A complete [`CoveragePlan`] preserves original requirements. [`ReceiptProvider`]
//! independently checks prior evidence; structured reports cannot authorize
//! completion by themselves. Legacy verification remains the default authority.
mod plan;
mod requirement;
mod provider;
mod report;
mod validate;
mod prepared;
mod outcome;
mod shadow;
mod stored;
mod stored_context;
mod stored_new;
mod stored_load;
mod stored_provider;
pub use stored::StoredReceipts;
pub use stored_context::{ReceiptContext, StoredReceipt};
pub use shadow::{ShadowReview, review_task_shadow};
pub use outcome::CoverageExecution;
pub use plan::CoveragePlan;
pub use requirement::{Requirement, RequirementKind};
pub use provider::{Candidate, ReceiptProvider};
pub use report::{CoverageReport, EvidenceUse, NodeDecision, NodeVerdict};
pub use prepared::PreparedReview;

/// Version of both the receipt-aware charter and structured response contract.
pub const VERSION: &str = "task-review-receipts-v1";
pub(crate) const CHARTER: &str = include_str!("charter.md");