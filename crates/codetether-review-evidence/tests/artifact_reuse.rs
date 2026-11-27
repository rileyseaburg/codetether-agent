mod common;
use codetether_review_evidence::*;
use common::Fixture;
const LEVEL: ProofLevel = ProofLevel::FocusedCiLike;

#[test]
fn missing_or_corrupt_result_objects_prevent_reuse() {
    let f = Fixture::new(DependencyKnowledge::Complete);
    let receipt = f.receipt(LEVEL);
    let path = f.output.path().join(f.report.hex());
    std::fs::write(&path, "corrupt").unwrap();
    assert_eq!(
        f.check(&receipt, LEVEL),
        ReuseDecision::FreshRequired(FreshReason::ArtifactUnavailable)
    );
    std::fs::remove_file(path).unwrap();
    assert_eq!(
        f.check(&receipt, LEVEL),
        ReuseDecision::FreshRequired(FreshReason::ArtifactUnavailable)
    );
}
