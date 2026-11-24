//! Claim identity conversion regression.

use super::TaskClaimResponse;

#[test]
fn maps_user_id_into_agent_identity() {
    let provenance = TaskClaimResponse {
        task_id: "task-1".to_string(),
        worker_id: "worker-1".to_string(),
        run_id: Some("run-1".to_string()),
        resume_attempt: Some(2),
        attempt_id: Some("run-1:attempt:2".to_string()),
        tenant_id: Some("tenant-1".to_string()),
        user_id: Some("user-1".to_string()),
        agent_identity_id: None,
        task_timeout_seconds: None,
        provider_keys: None,
        provider_key_source: None,
    }
    .into_provenance();
    assert_eq!(provenance.agent_identity_id.as_deref(), Some("user:user-1"));
}

#[test]
fn decodes_generation_without_inventing_legacy_identity() {
    let mut row = serde_json::json!({"task_id":"task", "worker_id":"worker"});
    let claim: TaskClaimResponse = serde_json::from_value(row.clone()).unwrap();
    assert_eq!(claim.resume_attempt, None);
    row["resume_attempt"] = serde_json::json!(0);
    let claim: TaskClaimResponse = serde_json::from_value(row.clone()).unwrap();
    assert_eq!(claim.resume_attempt, Some(0));
    row["resume_attempt"] = serde_json::json!(2);
    let claim: TaskClaimResponse = serde_json::from_value(row.clone()).unwrap();
    assert_eq!(claim.resume_attempt, Some(2));
    for bad in [
        serde_json::json!(-1),
        serde_json::json!(4294967296_u64),
        serde_json::json!("2"),
    ] {
        row["resume_attempt"] = bad;
        assert!(serde_json::from_value::<TaskClaimResponse>(row.clone()).is_err());
    }
}
