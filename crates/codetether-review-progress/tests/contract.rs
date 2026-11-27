//! No free-form output, reasoning, or credential fields cross the progress API.
use codetether_review_progress::{Id, ProgressEvent, ProgressHub, ReviewStage, Update};
use serde_json::json;

#[test]
fn typed_contract_rejects_raw_fields_and_unbounded_ids() {
    for bad in ["", "has spaces", "\nsecret", "../escape"] {
        assert!(Id::new(bad).is_err());
    }
    assert!(Id::new("a".repeat(129)).is_err());
    assert!(serde_json::from_value::<Id>(json!("has spaces")).is_err());
    for field in ["output", "reasoning", "credential", "arbitrary"] {
        let mut input = json!({"stage":"tool_started", "tool":null, "counts":{}});
        input[field] = json!("sensitive-data");
        assert!(serde_json::from_value::<Update>(input).is_err());
    }
    assert!(
        serde_json::from_value::<Update>(json!({
            "stage":"tool_started", "tool":"sensitive-data", "counts":{}
        }))
        .is_err()
    );
    let hub = ProgressHub::new(1, 2).unwrap();
    let event = hub
        .admit(Id::new("review").unwrap(), Id::new("task").unwrap())
        .unwrap();
    let encoded = serde_json::to_value(&event).unwrap();
    assert_eq!(
        serde_json::from_value::<ProgressEvent>(encoded.clone()).unwrap(),
        event
    );
    assert_eq!(event.stage, ReviewStage::Admitted);
    let mut forged = encoded;
    forged["output"] = json!("secret");
    assert!(serde_json::from_value::<ProgressEvent>(forged).is_err());
}
