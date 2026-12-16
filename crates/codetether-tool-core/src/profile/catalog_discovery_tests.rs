//! Tests for the prompt-size-bounded discovery catalog.

use super::retain_discovery_tools;
use codetether_provider_core::ToolDefinition;
use serde_json::json;

fn tool(name: &str) -> ToolDefinition {
    ToolDefinition {
        name: name.into(),
        description: String::new(),
        parameters: json!({}),
    }
}

#[test]
fn discovery_catalog_keeps_core_tools_and_hides_specialists() {
    let definitions = [
        "memory",
        "read",
        "exec_command",
        "session_task",
        "skill",
        "youtube",
    ]
    .into_iter()
    .map(tool)
    .collect();

    let retained = retain_discovery_tools(definitions);
    let names: Vec<_> = retained.iter().map(|tool| tool.name.as_str()).collect();

    assert_eq!(names, ["read", "exec_command", "session_task", "skill"]);
}

#[test]
fn local_and_coding_profiles_advertise_skills() {
    let tools = vec![tool("skill")];
    assert_eq!(super::super::lmstudio::retain_tools(tools.clone()).len(), 1);
    assert_eq!(super::retain_coding_tools(tools).len(), 1);
}

#[test]
fn qwen4_removes_parameter_prose_but_preserves_the_call_contract() {
    let mut exec = tool("exec_command");
    exec.parameters = json!({
        "type":"object",
        "properties":{
            "cmd":{"type":"string","description":"Run a command"},
            "justification":{"type":"string"},
            "tty":{"type":"boolean","default":false}
        },
        "required":["cmd","justification"],
        "example":{"cmd":"pwd"}
    });
    let tools = super::super::lmstudio::retain_qwen4_tools(vec![exec.clone(), tool("skill")]);
    assert_eq!(tools.len(), 1);
    let mut expected = exec.parameters;
    expected.as_object_mut().unwrap().remove("example");
    expected["properties"]["cmd"]
        .as_object_mut()
        .unwrap()
        .remove("description");
    assert_eq!(tools[0].parameters, expected);
}
