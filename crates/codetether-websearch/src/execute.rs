//! execute for web search.
use super::*;
impl WebSearchTool {
    pub(crate) async fn run(&self, params: Value) -> Result<ToolResult> {
        let p: Params = serde_json::from_value(params).context("Invalid params")?;

        if p.query.trim().is_empty() {
            return Ok(ToolResult::error("Query cannot be empty"));
        }
        let selected = p
            .backend
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .or_else(|| std::env::var(BACKEND_ENV).ok());
        let searxng = searxng::configured().is_some();
        let brave_creds = if needs_brave(selected.as_deref()) {
            brave::resolve().await
        } else {
            None
        };
        let order = match backend_order(selected.as_deref(), searxng, brave_creds.is_some()) {
            Ok(order) => order,
            Err(failure) => return Ok(report::config_error(&p.query, &failure)),
        };
        let max = p.max_results.clamp(1, 20);
        Ok(crate::fallback::search(&p.query, order, |backend| {
            self.attempt(backend, &p.query, max, brave_creds.as_ref())
        })
        .await)
    }
}

fn needs_brave(selected: Option<&str>) -> bool {
    matches!(
        selected.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        None | Some(
            "" | "auto"
                | "brave"
                | "brave-web"
                | "brave_web"
                | "brave-llm-context"
                | "brave_llm_context"
                | "brave-context"
                | "brave_context"
                | "llm-context"
                | "llm_context"
        )
    )
}
