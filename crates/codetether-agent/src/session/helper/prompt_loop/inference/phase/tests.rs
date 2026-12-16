use super::*;
fn result(tool: &str, status: &str) -> Message {
    Message {
        role: Role::Tool,
        content: vec![ContentPart::ToolResult {
            tool_call_id: "id".into(),
            content: format!(
                "Tool call feedback\n- tool: {tool}\n- status: {status}\n\nOutput:\nexample"
            ),
        }],
    }
}

#[test]
fn use_actual_outcomes_for_reasoning_switches() {
    assert!(select(&[]).thinking());
    assert!(!select(&[result("list", "success")]).thinking());
    assert!(select(&[result("read", "success")]).thinking());
    assert!(!select(&[result("edit", "success")]).thinking());
    assert!(select(&[result("edit", "failure")]).thinking());
    assert!(select(&[result("list", "failure"), result("glob", "success")]).thinking());
    assert!(
        select(&[
            result("list", "success"),
            Message {
                role: Role::User,
                content: vec![]
            }
        ])
        .thinking()
    );
}
