//! Goal token and elapsed-time accounting.
use super::Host;
use codetether_provider_core::CompletionResponse;
pub(super) async fn account_goal(
    host: &mut impl Host,
    response: &CompletionResponse,
) -> anyhow::Result<()> {
    let elapsed = host.progress().goal_accounted_at.elapsed();
    let accounted_at = std::time::Instant::now();
    let tokens = response
        .usage
        .prompt_tokens
        .saturating_add(response.usage.completion_tokens);
    host.account(tokens, elapsed)
        .await
        .map_err(|error| error.context(super::AccountingFailed))?;
    host.progress().goal_accounted_at = accounted_at;
    Ok(())
}
