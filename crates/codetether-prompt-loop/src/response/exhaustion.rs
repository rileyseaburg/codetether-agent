//! Reject a final answer that still lacks the requested execution evidence.
use super::BuildContext;
use crate::LoopState;
use codetether_prompt_policy::loop_constants as limits;
impl LoopState {
    /// Reject exhausted retries for a request that requires tool execution.
    /// # Errors
    /// Returns a build-mode exhaustion error when the task still lacks evidence.
    pub fn ensure_calls(&self, _context: BuildContext<'_>) -> anyhow::Result<bool> {
        if self.build_retries >= limits::BUILD_MODE_TOOL_FIRST_MAX_RETRIES
            && let Some(build) = &self.build
            && build.missing()
        {
            let missing = if build.targets.is_empty() {
                "a successful tool result"
            } else {
                "a successful edit or a change to the requested files"
            };
            anyhow::bail!(
                "Build mode could not verify {missing} after {} retries.",
                self.build_retries
            );
        }
        Ok(false)
    }
}
