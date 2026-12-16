use super::Host;
use codetether_provider_core::CompletionResponse;
use codetether_session_events::SessionEvent;
use std::time::Duration;
/// Record provider metrics, goal consumption and the live usage report.
/// # Arguments
/// `host` supplies native services; `response` supplies token counts;
/// `elapsed` is the duration of this completion step.
/// # Returns
/// Completes after accounting and optional event delivery. A closed event channel is ignored.
/// # Errors
/// Returns [super::AccountingFailed] context on journal failure, stopping execution.
/// # Examples
/// ```no_run
/// # async fn report(host: &mut impl codetether_prompt_loop::usage::Host, response: &codetether_provider_core::CompletionResponse) {
/// codetether_prompt_loop::usage::record(host, response, std::time::Duration::from_secs(1)).await.unwrap();
/// # }
/// ```
pub async fn record(
    host: &mut impl Host,
    response: &CompletionResponse,
    elapsed: Duration,
) -> anyhow::Result<()> {
    let (provider, model) = host.target();
    tracing::debug!(
        provider, model, finish_reason = ?response.finish_reason,
        prompt_tokens = response.usage.prompt_tokens,
        completion_tokens = response.usage.completion_tokens,
        total_tokens = response.usage.total_tokens,
        elapsed_ms = elapsed.as_millis() as u64,
        "Provider step completed"
    );
    codetether_provider_metrics::record_step_usage(provider, model, &response.usage);
    super::account::account_goal(host, response).await?;
    let Some(tx) = host.events() else {
        return Ok(());
    };
    let _ = tx
        .send(SessionEvent::UsageReport {
            prompt_tokens: response.usage.prompt_tokens,
            completion_tokens: response.usage.completion_tokens,
            duration_ms: elapsed.as_millis() as u64,
            model: host.target().1.to_owned(),
        })
        .await;
    Ok(())
}
