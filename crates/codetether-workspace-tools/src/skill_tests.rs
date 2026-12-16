//! Verify that capability filtering preserves the assigned workspace's skills.
use crate::{Capability, Host, Registry, finish};
use codetether_tool_core::{InvalidTool, Tool};
use std::{collections::HashMap, fs, path::PathBuf, sync::Arc};

#[derive(Default)]
struct Tools(HashMap<String, Arc<dyn Tool>>);

impl Registry for Tools {
    fn register(&mut self, tool: Arc<dyn Tool>) {
        self.0.insert(tool.id().into(), tool);
    }
    fn unregister(&mut self, id: &str) {
        self.0.remove(id);
    }
    fn list(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }
}

impl Host for Tools {
    type Registry = Self;
    fn lsp(_: String) -> Arc<dyn Tool> {
        Arc::new(InvalidTool::new())
    }
    fn scripting(_: PathBuf) -> Option<Arc<dyn Tool>> {
        None
    }
}

#[test]
fn read_only_swarm_uses_worktree_skills() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(".github/skills/ct-swarm-fixture");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("SKILL.md"), "worktree instructions").unwrap();
    let tools = finish::<Tools>(Tools::default(), root.path(), Capability::ReadOnly);
    assert!(tools.0["skill"].description().contains("ct-swarm-fixture"));
}
