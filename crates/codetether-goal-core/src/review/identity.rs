//! Canonical, domain-separated review identities and immutable descriptors.
use super::ReviewRequest;
use anyhow::Result;
use sha2::{Digest, Sha256};
use std::fmt::Write;

fn digest(domain: &[u8], value: &impl serde::Serialize) -> Result<String> {
    let mut hash = Sha256::new();
    hash.update(domain);
    hash.update(serde_json::to_vec(value)?);
    let mut encoded = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(encoded, "{byte:02x}")?;
    }
    Ok(encoded)
}
pub(super) fn id(request: &ReviewRequest) -> Result<String> {
    let key = (&request.session_id, &request.request_id);
    Ok(format!("review-{}", digest(b"task-review-v2/id\0", &key)?))
}
pub(super) fn descriptor(request: &ReviewRequest) -> Result<String> {
    digest(b"task-review-v2/descriptor\0", request)
}
