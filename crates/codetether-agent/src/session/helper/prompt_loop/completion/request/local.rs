//! Refresh goal context and advertise command polling only while it is usable.
use super::Runner;
use codetether_tool_catalog::promote;
use serde_json::json;

pub(super) fn prepare(runner: &mut Runner<'_>) {
    let model = &mut runner.inner.model;
    let session = &*runner.inner.session;
    let local = codetether_provider_openai::is_qwen4_provider(&model.provider_name);
    let idle = (local || session.agent == "chat")
        && crate::session::helper::request_state::greeting::no_tasks(session);
    model.system_prompt = if idle {
        // A goal can be cleared between steps. Drop any old live state.
        codetether_provider_core::runtime_context::split(&model.step.system_prompt).0
    } else {
        crate::session::tasks::runtime::compose(&model.system_prompt, &session.id)
    };
    if !local || !model.advertised.iter().any(|t| t.name == "list_tools") {
        return;
    }
    if !idle {
        for name in ["get_goal", "session_task"] {
            promote(&model.tools, &mut model.advertised, &json!({"tool": name}));
        }
    }
    if session.commands.pending().is_empty() {
        model.advertised.retain(|t| t.name != "write_stdin");
    } else {
        promote(
            &model.tools,
            &mut model.advertised,
            &json!({"tool":"write_stdin"}),
        );
    }
}
