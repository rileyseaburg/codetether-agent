pub struct NoClientReviewer;
#[async_trait::async_trait]
impl codetether_session_task::Host for NoClientReviewer {
    fn log_path(_: &str) -> anyhow::Result<std::path::PathBuf> {
        unreachable!()
    }
    async fn complete_goal(
        _: String,
        _: Option<String>,
        _: Option<String>,
        _: Option<String>,
    ) -> anyhow::Result<codetether_tool_core::ToolResult> {
        unreachable!()
    }
}
