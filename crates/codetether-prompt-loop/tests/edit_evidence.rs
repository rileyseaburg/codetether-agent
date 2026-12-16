//! Only a successful tool plus a changed file can satisfy an explicit edit.
use codetether_prompt_loop::{LoopState, response::BuildContext};
use codetether_provider_core::{ContentPart, Message, Role, ToolDefinition};
use codetether_repeat_guard::StepEvidence;

#[test]
fn actual_file_creation_after_failed_and_read_only_results() {
    let cwd = std::env::temp_dir();
    let name = format!("{}.rs", uuid::Uuid::new_v4());
    let messages = [Message {
        role: Role::User,
        content: vec![ContentPart::Text {
            text: format!("Create {name}"),
        }],
    }];
    let tools = [ToolDefinition {
        name: "write".into(),
        description: String::new(),
        parameters: Default::default(),
    }];
    let ctx = || BuildContext {
        agent: "build",
        messages: &messages,
        tools: &tools,
        cwd: &cwd,
    };
    let mut state = LoopState::new(None);
    let failed = StepEvidence::default();
    state.prepare_step(failed, ctx());
    state.record_step(failed, failed, 0).unwrap();
    assert!(state.tool_first(ctx(), "Done", false));
    let read = StepEvidence {
        successes: 1,
        discoveries: 1,
        ..failed
    };
    state.record_step(failed, read, 0).unwrap();
    assert!(state.tool_first(ctx(), "Done", false));
    std::fs::write(cwd.join(&name), "fn main() {}").unwrap();
    let edit = StepEvidence {
        successes: 2,
        discoveries: 2,
        ..read
    };
    state.record_step(read, edit, 1).unwrap();
    let verified = state.ensure_calls(ctx());
    std::fs::remove_file(cwd.join(name)).unwrap();
    assert!(verified.is_ok());
}
