//! Native session adapter for shared evidence runtime services.
pub(crate) fn gate_final_answer(answer: &str, session: &crate::session::Session) -> String {
    let state = crate::session::tasks::TaskLog::for_session(&session.id)
        .and_then(|log| log.read_all_blocking())
        .map(|events| codetether_goal_core::TaskState::from_log(&events));
    match state {
        Ok(state) => codetether_evidence_runtime::gate_with_tasks(
            answer,
            &session.id,
            &session.messages,
            &state,
        ),
        Err(error) => {
            tracing::warn!(session_id = %session.id, %error, "Cannot verify final task scope");
            format!(
                "Completion could not be verified because the task journal could not be read: {error}"
            )
        }
    }
}
