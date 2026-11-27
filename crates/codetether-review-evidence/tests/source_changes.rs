//! Unknown dependencies and source edits invalidate old evidence.
mod common;
use codetether_review_evidence::*;
use common::Fixture;
const LEVEL: ProofLevel = ProofLevel::FocusedCiLike;

#[test]
fn unknown_and_changed_sources_require_fresh_review() {
    let unknown = Fixture::new(DependencyKnowledge::Unknown);
    assert_eq!(
        unknown.check(&unknown.receipt(LEVEL), LEVEL),
        ReuseDecision::FreshRequired(FreshReason::UnknownDependencies)
    );
    let f = Fixture::new(DependencyKnowledge::Complete);
    let receipt = f.receipt(LEVEL);
    std::fs::write(f.source.path().join("code"), "changed").unwrap();
    assert_eq!(
        f.check(&receipt, LEVEL),
        ReuseDecision::FreshRequired(FreshReason::SourceChanged)
    );
}
