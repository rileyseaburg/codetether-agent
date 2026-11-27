use codetether_command_session::{Registry, tool_registration::ToolHost};
use codetether_tool_core::Tool;
use std::{path::PathBuf, sync::Arc};
#[derive(Default)]
pub struct Catalog(pub Vec<Arc<dyn Tool>>);
impl Catalog {
    pub fn new(commands: Arc<Registry>) -> Self {
        let mut catalog = Self::default();
        codetether_command_session::tool_registration::register_shared(
            &mut catalog,
            None,
            commands,
        );
        catalog
    }
    pub fn tool(&self, name: &str) -> Arc<dyn Tool> {
        self.0
            .iter()
            .find(|tool| tool.id() == name)
            .unwrap()
            .clone()
    }
}
impl ToolHost for Catalog {
    fn bash(_: Option<PathBuf>) -> Arc<dyn Tool> {
        Arc::new(codetether_bash_tool::BashTool::new())
    }
    fn exec(commands: Arc<Registry>, cwd: Option<PathBuf>) -> Arc<dyn Tool> {
        Arc::new(codetether_exec_command::ExecCommandTool::new(commands, cwd))
    }
    fn stdin(commands: Arc<Registry>) -> Arc<dyn Tool> {
        Arc::new(codetether_write_stdin::WriteStdinTool::new(commands))
    }
    fn register(&mut self, tool: Arc<dyn Tool>) {
        self.0.push(tool);
    }
}

pub async fn rejects_handle(catalog: &Catalog, id: u64) -> bool {
    !catalog
        .tool("write_stdin")
        .execute(serde_json::json!({"session_id": id}))
        .await
        .unwrap()
        .success
}
