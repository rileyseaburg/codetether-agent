use super::tool::Read;
use async_trait::async_trait;
use codetether_tool_core::Tool;
use codetether_tool_execution::Host;
use codetether_tool_reporting::ToolTuple;
use serde_json::Value;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
#[derive(Default)]
pub struct Execution {
    pub calls: Arc<AtomicUsize>,
    pub held: AtomicBool,
    pub hold_during_policy: bool,
}
#[async_trait]
impl Host for Execution {
    async fn ensure_running(&self, _: &str) -> anyhow::Result<()> {
        anyhow::ensure!(!self.held.load(Ordering::SeqCst), "goal paused");
        Ok(())
    }
    fn resolve(&self, _: &str) -> Option<Arc<dyn Tool>> {
        Some(Arc::new(Read(self.calls.clone())))
    }
    async fn policy(&self, _: &str, _: &Value) -> Option<ToolTuple> {
        if self.hold_during_policy {
            self.held.store(true, Ordering::SeqCst);
        }
        None
    }
    async fn coordinate(&self, _: &str, _: &Value) -> Option<ToolTuple> {
        None
    }
}
