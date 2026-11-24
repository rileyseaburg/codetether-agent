//! Invalid cancellation inputs fail without changing execution state.
use super::{Request, tests::row};
#[test]
fn rejects_malformed_requests_and_accepts_absence() {
    assert!(
        Request::from_run(&serde_json::json!({}), "task", "run", 2)
            .unwrap()
            .is_none()
    );
    let mut data = row();
    data["cancellation_request"] = serde_json::Value::Null;
    assert!(
        Request::from_run(&data, "task", "run", 2)
            .unwrap()
            .is_none()
    );
    for id in ["".to_string(), "x".repeat(129), "bad\nvalue".to_string()] {
        let mut data = row();
        data["cancellation_request"]["id"] = id.into();
        assert!(Request::from_run(&data, "task", "run", 2).is_err());
    }
    let mut data = row();
    data["cancellation_request"]["resume_attempt"] = 1.into();
    assert!(Request::from_run(&data, "task", "run", 2).is_err());
}
