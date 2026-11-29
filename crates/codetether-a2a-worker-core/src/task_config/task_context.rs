//! Task context builder helpers.

#[path = "task_author_binding.rs"]
mod task_author_binding;

use super::task_context_helpers;

pub(super) use super::task_context_struct::TaskContext;

trait BoardPromptPreamble {
    fn prompt_preamble(&self) -> String;
}
impl BoardPromptPreamble for super::board_context::BoardTaskContext {
    fn prompt_preamble(&self) -> String {
        format!(
            "Board Ticket: {}\nClaim Role: {}\nClaim Epoch: {}\nTarget Branch: {}",
            self.ticket_key,
            self.claim_role,
            self.claim_epoch,
            self.forgejo_branch.as_deref().unwrap_or("")
        )
    }
}

/// Derive execution settings without creating a session or invoking an agent.
///
/// # Arguments
/// * `task` - Raw task envelope, with optional nested metadata.
/// * `title` - Prompt fallback when prompt and description are absent.
///
/// # Returns
/// The resolved metadata, workspace, model, prompt, and resume settings.
///
/// # Examples
/// ```rust
/// use codetether_a2a_worker_core::task_config::build_task_context;
/// let context = build_task_context(&serde_json::json!({}), "fallback");
/// assert_eq!(context.prompt, "fallback");
/// ```
pub fn build_task_context(task: &serde_json::Value, title: &str) -> TaskContext {
    let metadata = super::task_metadata(task);
    let complexity_hint = super::metadata_str(&metadata, &["complexity"]);
    let model_tier =
        task_context_helpers::tier_from_metadata(&metadata, complexity_hint.as_deref());
    let workspace_id = task_context_helpers::context_workspace_id(task, &metadata);
    let resume_session_id = task_author_binding::resume_session_id(&metadata);
    let context_id = super::metadata_str(&metadata, &["context_id", "conversation_id"]);
    let preserve_session_workspace =
        task_author_binding::preserve_workspace(&metadata, &resume_session_id);
    let base_prompt = super::task_str(task, "prompt")
        .or_else(|| super::task_str(task, "description"))
        .unwrap_or(title);
    let board_metadata = serde_json::Value::Object(metadata.clone());
    let prompt = match super::board_context::parse_board_context(&board_metadata) {
        Some(board) if !base_prompt.starts_with("Board Ticket:") => {
            format!("{}\n\n{base_prompt}", board.prompt_preamble())
        }
        _ => base_prompt.to_string(),
    };
    TaskContext {
        worker_personality: super::metadata_str(
            &metadata,
            &["worker_personality", "personality", "agent_personality"],
        ),
        target_agent_name: super::metadata_str(&metadata, &["target_agent_name", "agent_name"]),
        selected_model: task_context_helpers::context_selected_model(task, &metadata),
        raw_agent: super::task_str(task, "agent_type")
            .or_else(|| super::task_str(task, "agent"))
            .unwrap_or("build")
            .to_string(),
        prompt,
        is_virtual_task: workspace_id
            .as_deref()
            .is_some_and(|v| v == "global" || v.is_empty()),
        metadata,
        resume_session_id,
        context_id,
        preserve_session_workspace,
        complexity_hint,
        model_tier,
        workspace_id,
    }
}

#[cfg(test)]
#[path = "task_context_tests.rs"]
mod tests;
