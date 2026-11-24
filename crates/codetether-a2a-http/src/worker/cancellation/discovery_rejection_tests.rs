//! Discovery rejects stale execution and incomplete searches.
use super::{discovery_tests::read, tests::row};
#[tokio::test]
async fn rejects_stale_claim_and_repeating_pages() {
    let mut stale = row();
    stale["resume_attempt"] = 3.into();
    let page = serde_json::json!({"runs":[stale],"next_cursor":null});
    assert!(read(vec![(200, page.to_string())]).await.0.is_err());
    let page = serde_json::json!({"runs":[{"task_id":"other"}],"next_cursor":"other"}).to_string();
    assert!(
        read(vec![(200, page.clone()), (200, page)])
            .await
            .0
            .is_err()
    );
}
#[tokio::test]
async fn distinguishes_absence_from_invalid_and_rejected_responses() {
    assert!(
        read(vec![(200, r#"{"runs":[],"next_cursor":null}"#.into())])
            .await
            .0
            .unwrap()
            .is_none()
    );
    for (status, body) in [
        (403, "secret-body"),
        (200, "secret-body"),
        (200, r#"{"runs":[]}"#),
    ] {
        let message = read(vec![(status, body.into())])
            .await
            .0
            .unwrap_err()
            .to_string();
        assert!(!message.contains("secret-body"));
    }
}
