use codetether_goal_core::review::ReviewRequest;
pub fn request() -> ReviewRequest {
    ReviewRequest {
        request_id: "req".into(),
        task_id: "task".into(),
        expected_revision: 1,
        evidence: "tests".into(),
        workspace: "/repo".into(),
        policy: "v2".into(),
        deadline_ms: 1000,
        session_id: "session".into(),
    }
}
