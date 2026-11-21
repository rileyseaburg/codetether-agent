//! Verify Roo-style first-turn full prompt vs continuation-turn delta prompt.

use crate::tui::human_relay::prompt::build_prompts;
use codetether_provider_core::{ContentPart, Message, Role, ToolDefinition};
use serde_json::json;

fn msg(role: Role, text: &str) -> Message {
    Message {
        role,
        content: vec![ContentPart::Text { text: text.into() }],
    }
}

#[test]
fn first_turn_includes_system_tools_and_user() {
    let tools = vec![ToolDefinition {
        name: "read".into(),
        description: "Read a file".into(),
        parameters: json!({"type": "object"}),
    }];
    let history = vec![
        msg(Role::System, "You are CodeTether."),
        msg(Role::User, "Inspect main.rs"),
    ];
    let prompts = build_prompts(&history, &tools).unwrap();
    assert_eq!(prompts.delta_prompt, prompts.full_prompt);
    assert!(prompts.delta_prompt.contains("You are CodeTether."));
    assert!(prompts.delta_prompt.contains("<tool_call>"));
    assert!(prompts.delta_prompt.contains("Inspect main.rs"));
}

#[test]
fn continuation_turn_only_copies_delta_while_full_retains_all() {
    let history = vec![
        msg(Role::System, "System secret preamble"),
        msg(Role::User, "First question"),
        msg(Role::Assistant, "First answer"),
        msg(Role::User, "Follow-up question"),
    ];
    let prompts = build_prompts(&history, &[]).unwrap();
    assert!(!prompts.delta_prompt.contains("System secret preamble"));
    assert!(!prompts.delta_prompt.contains("First answer"));
    assert!(prompts.delta_prompt.contains("Follow-up question"));
    assert!(prompts.full_prompt.contains("System secret preamble"));
    assert!(prompts.full_prompt.contains("First answer"));
}
