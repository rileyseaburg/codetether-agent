use codetether_tool_parallel::dispatch::{Host, ToolCall};
use serde_json::Value;
struct Dispatch;
impl Host for Dispatch {
    fn allow_parallel(&self) -> bool {
        true
    }
    async fn parallel(&mut self, _: &[ToolCall]) -> anyhow::Result<bool> {
        anyhow::bail!("checkpoint failed after execution")
    }
    async fn single(&mut self, _: usize, _: &str, _: &str, _: &Value) -> anyhow::Result<bool> {
        panic!("a failed executed batch must never be replayed")
    }
}
#[tokio::test]
async fn failed_parallel_execution_does_not_fall_back_to_sequential() {
    let error = codetether_tool_parallel::dispatch::run(&mut Dispatch, 1, crate::support::calls())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("checkpoint failed"));
}
