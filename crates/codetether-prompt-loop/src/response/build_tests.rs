//! Verify execution against the request active before a retry.
use super::*;
use codetether_provider_core::{ContentPart, Message, Role, ToolDefinition};
use std::path::Path;

fn exercise(request: &str, needs_edit: bool) {
    let messages = [Message {
        role: Role::User,
        content: vec![ContentPart::Text {
            text: request.into(),
        }],
    }];
    let tools = [ToolDefinition {
        name: "read".into(),
        description: String::new(),
        parameters: Default::default(),
    }];
    let context = || BuildContext {
        agent: "build",
        tools: &tools,
        messages: &messages,
        cwd: Path::new(env!("CARGO_MANIFEST_DIR")),
    };
    let mut state = LoopState::new(None);
    let mut before = StepEvidence::default();
    state.prepare_step(before, context());
    state.record_step(before, before, 0).unwrap();
    assert!(state.tool_first(context(), "done", false));
    let after = StepEvidence {
        successes: 1,
        discoveries: 1,
        ..before
    };
    state.record_step(before, after, 0).unwrap();
    assert_eq!(state.tool_first(context(), "done", false), needs_edit);
    if needs_edit {
        assert!(state.ensure_calls(context()).is_err());
    }
    before.human = 1;
    state.prepare_step(before, context());
    assert!(state.tool_first(context(), "done", false));
}

#[test]
fn read_cannot_substitute_for_requested_edit() {
    exercise("In build mode, make a concrete change in Cargo.toml", true);
}

#[test]
fn successful_investigation_satisfies_read_only_request() {
    exercise("Investigate Cargo.toml", false);
}
