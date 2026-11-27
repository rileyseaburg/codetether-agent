use async_trait::async_trait;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
pub struct Read(pub Arc<AtomicUsize>);
#[async_trait]
impl Tool for Read {
    fn id(&self) -> &str {
        "read"
    }
    fn name(&self) -> &str {
        "Read"
    }
    fn description(&self) -> &str {
        "Test read"
    }
    fn parameters(&self) -> Value {
        json!({})
    }
    async fn execute(&self, input: Value) -> anyhow::Result<ToolResult> {
        self.0.fetch_add(1, Ordering::SeqCst);
        if input["hang"] == true {
            std::future::pending::<()>().await;
        }
        Ok(ToolResult::success("done"))
    }
}
