use super::*;
use serde_json::{Value, json};

fn envelope() -> Value {
    json!({"task": {"metadata": {"board": {
        "board_id": "b1", "ticket_id": "t1", "ticket_key": "BRD-14",
        "claim_epoch": 7, "claim_role": "worker", "forgejo_repository": "org/repo",
        "forgejo_branch": "feature/14", "forgejo_pr_number": 42
    }}}})
}

#[test]
fn parses_real_task_metadata() {
    let task = envelope();
    let ctx = parse_board_context(&task["task"]["metadata"]).unwrap();
    assert_eq!(
        ctx,
        BoardTaskContext {
            board_id: "b1".into(),
            ticket_id: "t1".into(),
            ticket_key: "BRD-14".into(),
            claim_epoch: 7,
            claim_role: "worker".into(),
            forgejo_repository: Some("org/repo".into()),
            forgejo_branch: Some("feature/14".into()),
            forgejo_pr_number: Some(42),
        }
    );
    assert!(parse_board_context(&task).is_none());
}

#[test]
fn rejects_invalid_required_fields() {
    for field in [
        "board_id",
        "ticket_id",
        "ticket_key",
        "claim_role",
        "claim_epoch",
    ] {
        let mut task = envelope();
        task["task"]["metadata"]["board"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert!(parse_board_context(&task["task"]["metadata"]).is_none());
        let invalid = if field == "claim_epoch" {
            vec![json!(0), json!(-1), json!(1.5), json!("7"), Value::Null]
        } else {
            vec![
                json!(""),
                json!("x\ny"),
                json!("\u{7f}"),
                json!(1),
                Value::Null,
            ]
        };
        for value in invalid {
            task["task"]["metadata"]["board"][field] = value;
            assert!(parse_board_context(&task["task"]["metadata"]).is_none());
        }
    }
    for metadata in [Value::Null, json!({}), json!({"board": []})] {
        assert!(parse_board_context(&metadata).is_none());
    }
}

#[test]
fn optional_fields_and_epoch_boundary() {
    let mut task = envelope();
    let board = task["task"]["metadata"]["board"].as_object_mut().unwrap();
    board.insert("claim_epoch".into(), json!(u64::MAX));
    board.remove("forgejo_repository");
    board.insert("forgejo_branch".into(), json!(false));
    board.insert("forgejo_pr_number".into(), json!(0));
    let ctx = parse_board_context(&task["task"]["metadata"]).unwrap();
    assert_eq!(ctx.claim_epoch, u64::MAX);
    assert_eq!(
        (
            ctx.forgejo_repository,
            ctx.forgejo_branch,
            ctx.forgejo_pr_number
        ),
        (None, None, None)
    );
}

#[test]
fn constructs_heartbeat_and_pr_trailers() {
    let task = envelope();
    let ctx = parse_board_context(&task["task"]["metadata"]).unwrap();
    assert_eq!(ctx.heartbeat_path(), "/v1/tickets/t1/heartbeat");
    for (seconds, expected) in [
        (0, 60),
        (59, 60),
        (60, 60),
        (300, 300),
        (86400, 86400),
        (u32::MAX, 86400),
    ] {
        assert_eq!(
            ctx.heartbeat_payload("worker-1", seconds),
            json!({
                "worker_id": "worker-1", "claim_epoch": 7, "lease_seconds": expected
            })
        );
    }
    assert_eq!(
        ctx.pr_trailers(),
        "Ticket: BRD-14\nCodeTether-Ticket-ID: t1"
    );
}
