mod common;
use codetether_review_evidence::*;
use common::Fixture;
const LEVEL: ProofLevel = ProofLevel::FocusedCiLike;

#[test]
fn signed_roundtrip_is_reusable_but_mutation_and_wrong_key_are_not() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    let receipt = f.receipt(LEVEL);
    let json = serde_json::to_vec(&receipt).unwrap();
    let mut decoded: Receipt = serde_json::from_slice(&json).unwrap();
    assert!(matches!(
        f.check(&decoded, LEVEL),
        ReuseDecision::Reusable { .. }
    ));
    decoded.claims.namespace = "attacker".into();
    assert_eq!(
        f.check(&decoded, LEVEL),
        ReuseDecision::FreshRequired(FreshReason::Unauthenticated)
    );
    let rogue = SigningAuthority::from_seed(receipt.issuer.clone(), &[2; 32]).unwrap();
    assert_eq!(
        f.check(&rogue.issue(f.claims(LEVEL)).unwrap(), LEVEL),
        ReuseDecision::FreshRequired(FreshReason::Unauthenticated)
    );
}

#[test]
fn authentic_receipts_still_need_exact_context_and_requirement() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    for field in ["namespace", "execution", "requirement"] {
        let mut claims = f.claims(LEVEL);
        match field {
            "namespace" => claims.namespace = "other".into(),
            "execution" => claims.execution_id = "other".into(),
            "requirement" => claims.requirement_id = "other".into(),
            _ => unreachable!(),
        }
        assert!(matches!(
            f.check(&f.signer.issue(claims).unwrap(), LEVEL),
            ReuseDecision::FreshRequired(_)
        ));
    }
    let mut claims = f.claims(LEVEL);
    claims.required_text_digest = Digest::of(b"different text");
    assert!(f.signer.issue(claims).is_err());
}
