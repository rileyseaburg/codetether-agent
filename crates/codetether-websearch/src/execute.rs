//! execute for web search.
use super::*;
use crate::backend::BackendContext;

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
        let (searxng_url, brave_creds) = tokio::join!(
            async {
                match needs_searxng(selected.as_deref()) {
                    true => searxng::resolve(&self.client).await,
                    false => None,
                }
            },
            async {
                match needs_brave(selected.as_deref()) {
                    true => brave::resolve().await,
                    false => None,
                }
            }
        );
        let order = match backend_order(
            selected.as_deref(),
            searxng_url.is_some(),
            brave_creds.is_some(),
        ) {
            Ok(order) => order,
            Err(failure) => return Ok(report::config_error(&p.query, &failure)),
        };
        let ctx = BackendContext {
            searxng_url: searxng_url.as_deref(),
            brave: brave_creds.as_ref(),
        };
        let max = p.max_results.clamp(1, 20);
        Ok(crate::fallback::search(&p.query, order, |backend| {
            self.attempt(backend, &p.query, max, &ctx)
        })
        .await)
    }
}

fn needs_searxng(selected: Option<&str>) -> bool {
    matches!(
        selected.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        None | Some("" | "auto" | "searxng")
    )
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
