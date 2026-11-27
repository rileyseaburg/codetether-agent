mod common;
use codetether_review_evidence::*;
use common::Fixture;
const LEVEL: ProofLevel = ProofLevel::FocusedCiLike;

#[test]
fn every_binding_identity_affects_the_digest_and_reuse() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    for field in [
        "environment",
        "toolchain",
        "policy",
        "manifest",
        "requirement",
    ] {
        let mut changed = f.binding.clone();
        match field {
            "environment" => changed.environment.push('x'),
            "toolchain" => changed.toolchain.push('x'),
            "policy" => changed.policy.push('x'),
            "manifest" => changed.manifest = Digest::of(b"different"),
            "requirement" => changed.requirement = Digest::of(b"different"),
            _ => unreachable!(),
        }
        assert_ne!(changed.digest().unwrap(), f.binding.digest().unwrap());
        let mut request = f.request(LEVEL);
        request.binding = &changed;
        let result = validate_reuse(
            &f.receipt(LEVEL),
            &request,
            &f.signer.trust_anchor(),
            &f.store,
            &ReusePolicy::default(),
        );
        assert_eq!(
            result,
            ReuseDecision::FreshRequired(FreshReason::BindingChanged)
        );
    }
}
