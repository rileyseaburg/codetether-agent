//! Enforced ephemeral compaction at the provider boundary; never replay overflow.
use crate::{View, context};
use anyhow::{Context, Result};
use codetether_context_policy::request::recovery::is_prompt_too_long_error;
use codetether_provider_core::{
    CompletionRequest, CompletionResponse, ContentPart, Message, Provider,
};
use std::sync::Arc;

pub(super) async fn complete<V: View>(
    view: &mut V,
    provider: Arc<dyn Provider>,
    mut request: CompletionRequest,
    history: &[Message],
) -> Result<CompletionResponse> {
    let question = request
        .messages
        .last()
        .context("missing side question")?
        .clone();
    let mut budget = 24_000;
    request.messages = context::select_budgeted(history, &request.model, question.clone(), budget)?;
    for attempt in 0..3 {
        match provider.complete(request.clone()).await {
            Ok(response) => return Ok(response),
            Err(error) => {
                let diagnostic = anyhow::anyhow!(format!("{error:#}"));
                if !is_prompt_too_long_error(&diagnostic) || attempt == 2 {
                    return Err(error);
                }
                budget /= 3;
                let compacted = match context::select_budgeted(
                    history,
                    &request.model,
                    question.clone(),
                    budget,
                ) {
                    Ok(messages) => messages,
                    Err(compaction) => return Err(error.context(compaction.to_string())),
                };
                if text_bytes(&compacted) >= text_bytes(&request.messages) {
                    return Err(error.context("Side-question context cannot be reduced further without truncating the question"));
                }
                request.messages = compacted;
                view.set_status(format!(
                    "/ask: compacting context after rejection; retry {}/2…",
                    attempt + 1
                ));
            }
        }
    }
    unreachable!("the final attempt always returns")
}

fn text_bytes(messages: &[Message]) -> usize {
    messages
        .iter()
        .flat_map(|message| &message.content)
        .map(|part| match part {
            ContentPart::Text { text } => text.len(),
            _ => 0,
        })
        .sum()
}
