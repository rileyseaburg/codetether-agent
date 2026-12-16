//! Safe A2A worker registries advertise skills for their own workspace.
use crate::{Registry, Workflow, Workspace, register_safe_tools};
use codetether_provider_core::Provider;
use codetether_tool_core::{InvalidTool, Tool};
use std::{fs, sync::Arc};

struct Worker;
impl Registry for Worker {
    type Registry = Vec<Arc<dyn Tool>>;
    fn new_registry() -> Self::Registry {
        Vec::new()
    }
    fn register(registry: &mut Self::Registry, tool: Arc<dyn Tool>) {
        registry.push(tool);
    }
}
impl Workspace for Worker {
    fn lsp(_: String) -> Arc<dyn Tool> {
        Arc::new(InvalidTool::new())
    }
    fn multiedit() -> Arc<dyn Tool> {
        unreachable!()
    }
    fn undo() -> Arc<dyn Tool> {
        unreachable!()
    }
}
impl Workflow for Worker {
    fn mcp_bridge() -> Arc<dyn Tool> {
        unreachable!()
    }
    fn rlm(_: Arc<dyn Provider>, _: String) -> Arc<dyn Tool> {
        unreachable!()
    }
    fn ralph(_: Arc<dyn Provider>, _: String) -> Arc<dyn Tool> {
        unreachable!()
    }
    fn go(_: Option<Arc<dyn Fn(String) + Send + Sync>>) -> Arc<dyn Tool> {
        unreachable!()
    }
}

#[test]
fn safe_worker_advertises_copilot_skill() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(".github/skills/ct-worker-fixture");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("SKILL.md"), "worker instructions").unwrap();
    let mut tools = Worker::new_registry();
    register_safe_tools::<Worker>(&mut tools, root.path(), &root.path().to_owned());
    let skill = tools.iter().find(|tool| tool.id() == "skill").unwrap();
    assert!(skill.description().contains("ct-worker-fixture"));
}
