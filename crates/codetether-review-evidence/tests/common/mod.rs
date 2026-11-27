#![allow(dead_code)]
use codetether_review_evidence::*;
mod build;
mod claims;
pub struct Fixture {
    pub source: tempfile::TempDir,
    pub output: tempfile::TempDir,
    pub manifest: Manifest,
    pub binding: Fingerprint,
    pub store: ArtifactStore,
    pub signer: SigningAuthority,
    pub report: Digest,
}
impl Fixture {
    pub fn request(&self, level: ProofLevel) -> ReuseRequest<'_> {
        ReuseRequest {
            requirement_id: "FR09",
            required_text_digest: self.binding.requirement,
            binding: &self.binding,
            manifest: &self.manifest,
            namespace: "tenant/session",
            execution_id: "execution-1",
            required_level: level,
            now: 15,
        }
    }
    pub fn check(&self, receipt: &Receipt, level: ProofLevel) -> ReuseDecision {
        validate_reuse(
            receipt,
            &self.request(level),
            &self.signer.trust_anchor(),
            &self.store,
            &ReusePolicy::default(),
        )
    }
}
