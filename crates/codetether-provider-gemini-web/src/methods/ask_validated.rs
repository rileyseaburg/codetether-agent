//! Provider ask validated.
use super::protocol_retry::Retry;
use crate::*;
impl GeminiWebProvider {
    pub(crate) async fn ask_validated(
        &self,
        prompt: &str,
        model: &str,
        tools: &[ToolDefinition],
        messages: &[Message],
    ) -> Result<(String, Vec<(String, String)>)> {
        let mut text = self.ask(prompt, model).await?;
        let mut previous = None;
        loop {
            let error = match tool_validation::extract(&text, tools, messages) {
                Ok(parts) => return Ok(parts),
                Err(error) => error,
            };
            let Some(retry) = Retry::after(previous, prompt, &text, &format!("{error:#}")) else {
                return Err(error).context("Gemini Web tool protocol retry failed");
            };
            tracing::warn!(
                error = %format!("{error:#}"),
                extension_free = retry.extension_free,
                "Gemini Web emitted invalid tool protocol; retrying with a corrective suffix"
            );
            text = self.ask(&retry.prompt, model).await?;
            previous = Some(retry);
        }
    }
}
