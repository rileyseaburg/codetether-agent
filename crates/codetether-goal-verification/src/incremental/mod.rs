//! Explicitly versioned, owner-configured receipt-aware review in shadow mode.
//!
//! A complete [`CoveragePlan`] preserves original requirements. [`ReceiptProvider`]
//! independently checks prior evidence; structured reports cannot authorize
//! completion by themselves. Legacy verification remains the default authority.
mod outcome;
mod plan;
mod prepared;
mod provider;
mod report;
mod requirement;
mod shadow;
mod stored;
mod stored_context;
mod stored_load;
mod stored_new;
mod stored_provider;
mod validate;
pub use outcome::CoverageExecution;
pub use plan::CoveragePlan;
pub use prepared::PreparedReview;
pub use provider::{Candidate, ReceiptProvider};
pub use report::{CoverageReport, EvidenceUse, NodeDecision, NodeVerdict};
pub use requirement::{Requirement, RequirementKind};
pub use shadow::{ShadowReview, review_task_shadow};
pub use stored::StoredReceipts;
pub use stored_context::{ReceiptContext, StoredReceipt};

/// Version of both the receipt-aware charter and structured response contract.
pub const VERSION: &str = "task-review-receipts-v1";
pub(crate) const CHARTER: &str = include_str!("charter.md");
