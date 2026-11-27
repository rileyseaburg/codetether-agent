use codetether_session_events::SessionResult;
#[test]
fn old_results_deserialize_without_exhaustion() {
    let result: SessionResult =
        serde_json::from_str(r#"{"text":"done","session_id":"old"}"#).unwrap();
    assert!(!result.budget_exhausted);
}
#[test]
fn step_exhaustion_survives_result_serialization() {
    let result = SessionResult {
        text: "partial".into(),
        session_id: "bounded".into(),
        budget_exhausted: true,
    };
    let restored: SessionResult =
        serde_json::from_str(&serde_json::to_string(&result).unwrap()).unwrap();
    assert!(restored.budget_exhausted);
    assert_eq!(restored.session_id, "bounded");
}
