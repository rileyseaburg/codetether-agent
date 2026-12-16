//! Runtime discovery and activation of compact-profile tools.

use super::super::Runner;
use super::call::Call;
use anyhow::Result;
use codetether_tool_catalog::promote;

/// Handles the virtual `list_tools` call.
///
/// A request for one exact tool both returns its schema and adds that schema to
/// the next provider request. This keeps the default catalog compact without
/// making the rest of the executable registry unreachable.
pub(super) async fn run(runner: &mut Runner<'_>, call: &Call) -> Result<bool> {
    promote(
        &runner.inner.model.tools,
        &mut runner.inner.model.advertised,
        &call.input,
    );
    let model = &runner.inner.model;
    let short = if codetether_provider_openai::is_qwen4_provider(&model.provider_name) {
        super::compact::names(&model.tools, &call.input)
    } else {
        None
    };
    let content = short.unwrap_or_else(|| {
        super::super::super::bootstrap::list_tools_bootstrap_output(&model.tools, &call.input)
    });
    runner.inner.progress.tools_executed += 1;
    super::simple::record(runner, call, content, true).await;
    Ok(false)
}
