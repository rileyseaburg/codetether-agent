//! Serialized durable operations within the service-owned directory.
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// Journal store; each journal serializes writes through its own transaction lock.
/// # Examples
/// ```no_run
/// let store = codetether_task_store_service::Store::new("/var/lib/codetether-tasks".into());
/// ```
pub struct Store {
    root: PathBuf,
    pub(crate) reviews: Option<crate::ReviewOwner>,
}
impl Store {
    /// Select the private, service-owned storage directory.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            reviews: None,
        }
    }
    /// Attach an administrator-created, process-lifetime review owner once.
    ///
    /// Wire requests cannot select or replace this authority.
    /// # Arguments
    /// `owner` must enforce the service's confinement, workspace and policy.
    /// # Returns
    /// This store with v2 negotiation enabled; history remains unchanged.
    /// # Errors
    /// Rejects replacement or an owner without authenticated parent controls.
    /// # Examples
    /// Initialize with `Store::new(root).with_review_owner(owner)?`, then call
    /// `recover_reviews(uid)` before accepting connections.
    pub fn with_review_owner(mut self, owner: crate::ReviewOwner) -> Result<Self> {
        ensure!(self.reviews.is_none(), "review owner already attached");
        ensure!(owner.controls.is_some(), "REVIEW_CONTROL_SOURCE_REQUIRED");
        self.reviews = Some(owner);
        Ok(self)
    }
    pub(crate) fn path(&self, uid: u32, key: &str) -> Result<PathBuf> {
        ensure!(
            key.len() <= 4096 && key.starts_with('/'),
            "invalid journal key"
        );
        let hash = format!("{:x}", Sha256::digest(key.as_bytes()));
        Ok(self
            .root
            .join(uid.to_string())
            .join(format!("{hash}.jsonl")))
    }
}
