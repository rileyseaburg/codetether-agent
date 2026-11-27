use super::*;

#[test]
fn blocked_pass_requires_real_evidence_and_complete_coverage() {
    let request = VerificationRequest {
        objective: "Ship".into(),
        success_criteria: vec!["Deploy".into(), "Test".into()],
        forbidden: vec![],
        claimed: GoalStatus::Blocked,
        evidence: "claim".into(),
    };
    for report in [
        "VERDICT: PASS",
        "REAL — service — refused connection\nVERDICT: PASS",
        "REAL — service — refused connection\nCOVERED — 1 — unavailable\nVERDICT: PASS",
        "REAL — service — refused connection\nCOVERED — 1 — unavailable\nCOVERED — 2 — unavailable\nOPEN — docs — write them\nVERDICT: PASS",
    ] {
        assert!(matches!(parse(report, &request), Verdict::Fail { .. }));
    }
    assert!(matches!(
        parse(
            "CLASSIFICATION — external_outage\nREAL — service — observed connection refusal\nCOVERED — 1 — cannot deploy without service\nCOVERED — 2 — cannot run remaining live test without service\nVERDICT: PASS",
            &request
        ),
        Verdict::Pass
    ));
}

#[test]
fn empty_criteria_still_require_the_whole_objective() {
    let mut request = VerificationRequest {
        objective: "Ship".into(),
        success_criteria: vec![],
        forbidden: vec![],
        claimed: GoalStatus::Blocked,
        evidence: "claim".into(),
    };
    assert!(matches!(
        parse("REAL — service — refused\nVERDICT: PASS", &request),
        Verdict::Fail { .. }
    ));
    request.claimed = GoalStatus::Complete;
    assert!(matches!(parse("VERDICT: PASS", &request), Verdict::Pass));
}

#[path = "blocked_authorization_tests.rs"]
mod authorization;
