use super::*;

fn tool(name: &str) -> ToolDefinition {
    ToolDefinition {
        name: name.into(),
        description: String::new(),
        parameters: serde_json::json!({}),
    }
}

#[test]
fn only_current_schemas_survive_and_live_handles_are_not_saved() {
    let saved = extras(
        &[tool("read")],
        &[tool("read"), tool("web"), tool("write_stdin"), tool("git")],
    );
    assert_eq!(saved, ["web", "git"]);
    let allowed = available(&[tool("git")], &saved);
    assert_eq!(allowed.len(), 1);
    assert_eq!(allowed[0].name, "git");
}

#[test]
fn bound_specialists_and_keep_the_latest_activation() {
    let all = (0..20).map(|n| tool(&n.to_string())).collect::<Vec<_>>();
    assert_eq!(extras(&[], &all), ["14", "15", "16", "17", "18", "19"]);
}
