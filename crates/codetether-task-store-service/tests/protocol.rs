use codetether_task_store_client::Request;
use codetether_task_store_service::{Reviewer, Store};

struct NeverReview;
impl Reviewer for NeverReview {
    fn verify(&self, _: &codetether_goal_core::Task, _: &str) -> anyhow::Result<String> {
        panic!("read must not review")
    }
}
#[test]
fn protocol_has_no_rewrite_delete_or_impersonation_operation() {
    for body in [
        r#"{"key":"/task","action":{"operation":"delete"}}"#,
        r#"{"key":"/task","action":{"operation":"replace","events":[]}}"#,
        r#"{"key":"/task","uid":1001,"action":{"operation":"read"}}"#,
    ] {
        assert!(serde_json::from_str::<Request>(body).is_err());
    }
}
#[test]
fn journal_key_never_becomes_a_filesystem_path() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::new(directory.path().into());
    let request =
        serde_json::from_str(r#"{"key":"/../../etc/passwd","action":{"operation":"read"}}"#)
            .unwrap();
    assert!(
        store
            .handle(1000, request, &NeverReview)
            .unwrap()
            .events
            .is_empty()
    );
}
