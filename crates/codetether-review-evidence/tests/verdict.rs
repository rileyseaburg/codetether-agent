mod common;
use codetether_review_evidence::*;
use common::Fixture;

#[test]
fn fail_and_partial_are_never_passes() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    for verdict in [Verdict::Fail, Verdict::Partial] {
        let mut claims = f.claims(ProofLevel::StaticLocal);
        claims.verdict = verdict;
        assert_eq!(
            f.check(&f.signer.issue(claims).unwrap(), ProofLevel::StaticLocal),
            ReuseDecision::FreshRequired(FreshReason::NotPassing)
        );
    }
}
