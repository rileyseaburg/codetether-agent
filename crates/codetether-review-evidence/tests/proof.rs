mod common;
use codetether_review_evidence::*;
use common::Fixture;

#[test]
fn categories_have_no_automatic_promotion_or_external_reuse() {
    use ProofLevel::*;
    let f = Fixture::new(DependencyKnowledge::Complete);
    let levels = [
        StaticLocal,
        MockedLocal,
        FocusedCiLike,
        LiveDeployment,
        RealPlatform,
    ];
    for observed in levels {
        for required in levels {
            let result = f.check(&f.receipt(observed), required);
            let permitted =
                observed == required && !matches!(observed, LiveDeployment | RealPlatform);
            assert_eq!(matches!(result, ReuseDecision::Reusable { .. }), permitted);
        }
    }
}

#[test]
fn explicit_policy_keeps_the_actual_category() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    let policy = ReusePolicy {
        level_substitutions: vec![(ProofLevel::FocusedCiLike, ProofLevel::StaticLocal)],
        external_max_age_secs: None,
    };
    let result = validate_reuse(
        &f.receipt(ProofLevel::StaticLocal),
        &f.request(ProofLevel::FocusedCiLike),
        &f.signer.trust_anchor(),
        &f.store,
        &policy,
    );
    assert_eq!(
        result,
        ReuseDecision::Reusable {
            observed_level: ProofLevel::StaticLocal
        }
    );
}
