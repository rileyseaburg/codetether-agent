mod common;
use codetether_review_evidence::*;
use common::Fixture;

#[test]
fn expiry_and_future_issuance_always_require_fresh_evidence() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    for (issued_at, expires_at) in [(1, 15), (16, 20)] {
        let mut claims = f.claims(ProofLevel::LiveDeployment);
        claims.issued_at = issued_at;
        claims.expires_at = expires_at;
        assert_eq!(
            f.check(&f.signer.issue(claims).unwrap(), ProofLevel::LiveDeployment),
            ReuseDecision::FreshRequired(FreshReason::InvalidTime)
        );
    }
}

#[test]
fn bounded_external_policy_never_overrides_expiry() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    let receipt = f.receipt(ProofLevel::RealPlatform);
    let mut request = f.request(ProofLevel::RealPlatform);
    let policy = ReusePolicy {
        external_max_age_secs: Some(5),
        ..Default::default()
    };
    let check = |request: &ReuseRequest<'_>| {
        validate_reuse(
            &receipt,
            request,
            &f.signer.trust_anchor(),
            &f.store,
            &policy,
        )
    };
    assert!(matches!(check(&request), ReuseDecision::Reusable { .. }));
    request.now = 16;
    assert_eq!(
        check(&request),
        ReuseDecision::FreshRequired(FreshReason::ExternalFreshness)
    );
    request.now = 20;
    assert_eq!(
        check(&request),
        ReuseDecision::FreshRequired(FreshReason::InvalidTime)
    );
}
