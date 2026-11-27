use super::*;
#[test]
fn administrator_authorization_is_never_a_passing_goal_blocker() {
    let request = VerificationRequest {
        objective: "Notifications".into(),
        success_criteria: vec![],
        forbidden: vec![],
        claimed: GoalStatus::Blocked,
        evidence: String::new(),
    };
    let report = "CLASSIFICATION — authorization\nREAL — expired SPIRE — administrator must renew enrollment\nCOVERED — 1 — pending renewal\nVERDICT: PASS";
    assert!(matches!(parse(report, &request), Verdict::Fail { .. }));
}
