use super::build_task_context;
use serde_json::json;

#[test]
fn reads_reusable_a2a_context_from_task_metadata() {
    let task = json!({
        "metadata": {
            "protocol": "codetether.forgejo-author.v1",
            "server_author_binding_verified": true,
            "context_id": "forgejo_pr_42_context",
            "resume_session_id": "author-session",
            "provenance_verified": true,
            "preserve_session_workspace": true
        },
        "prompt": "continue review"
    });
    let context = build_task_context(&task, "fallback");
    assert_eq!(context.context_id.as_deref(), Some("forgejo_pr_42_context"));
    assert!(context.preserve_session_workspace);
}

#[test]
fn accepts_legacy_conversation_id_alias() {
    let task = json!({
        "metadata": {"conversation_id": "forgejo_pr_42_legacy"}
    });
    let context = build_task_context(&task, "fallback");
    assert_eq!(context.context_id.as_deref(), Some("forgejo_pr_42_legacy"));
    assert!(!context.preserve_session_workspace);
}

#[test]
fn prepends_board_ticket_preamble_when_board_metadata_present() {
    let task = json!({
        "metadata": {"board": {
            "board_id":"b1", "ticket_id":"t1", "ticket_key":"SAMPLE-4",
            "claim_epoch":2, "claim_role":"implement", "forgejo_branch":"ct/sample-4"
        }},
        "prompt": "Implement the requested change"
    });
    let context = build_task_context(&task, "fallback");
    assert!(context.prompt.starts_with("Board Ticket: SAMPLE-4"));
    assert!(context.prompt.contains("Claim Role: implement"));
    assert!(context.prompt.contains("Claim Epoch: 2"));
    assert!(context.prompt.contains("Target Branch: ct/sample-4"));
    assert!(context.prompt.ends_with("Implement the requested change"));
}

#[test]
fn preserves_unmodified_prompts_and_prompt_fallbacks() {
    let plain = build_task_context(&json!({"prompt":"plain"}), "title");
    assert_eq!(plain.prompt, "plain");
    assert_eq!(plain.raw_agent, "build");
    let prefixed = build_task_context(
        &json!({
            "metadata":{"board":{"board_id":"b","ticket_id":"t","ticket_key":"K-1","claim_epoch":1,"claim_role":"worker"}},
            "prompt":"Board Ticket: K-1\nexisting body"
        }),
        "title",
    );
    assert_eq!(prefixed.prompt, "Board Ticket: K-1\nexisting body");
    assert_eq!(
        build_task_context(&json!({"description":"description"}), "title").prompt,
        "description"
    );
    assert_eq!(build_task_context(&json!({}), "title").prompt, "title");
}
