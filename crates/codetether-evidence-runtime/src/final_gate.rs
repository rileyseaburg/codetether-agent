//! Apply evidence checks and persist scope evidence before final response.
use codetether_provider_core::Message;

/// Apply the configured final-answer gate and persist its scope evidence.
/// # Arguments
/// `answer` is the proposed final response; `session_id` and `messages` identify
/// the session and supply the scope/evidence content.
/// # Returns
/// The original, warned or rewritten answer with any missing-scope notice.
/// Persistence retains scope hints; transcript observations never create project beliefs.
/// # Examples
/// ```no_run
/// let _answer = codetether_evidence_runtime::gate_final_answer("Reviewed.", "s", &[]);
/// ```
pub fn gate(answer: &str, session_id: &str, messages: &[Message]) -> String {
    gate_with_tasks(answer, session_id, messages, &Default::default())
}
/// Gate a response using the durable current task state when it exists.
/// # Arguments
/// `answer`, `session_id`, and `messages` describe the current response; `state`
/// supplies current requirements and statuses, including cancellations.
/// # Returns
/// The checked answer; task state overrides transcript-derived scope hints.
/// # Examples
/// ```no_run
/// let answer = codetether_evidence_runtime::gate_with_tasks("Reviewed", "s", &[], &Default::default());
/// assert!(!answer.is_empty());
/// ```
pub fn gate_with_tasks(
    answer: &str,
    session_id: &str,
    messages: &[Message],
    state: &codetether_goal_core::TaskState,
) -> String {
    if let Some(notice) = super::review_gate::notice(state) {
        return notice;
    }
    let mode = super::gate_mode::current();
    if mode == super::gate_mode::GateMode::Off {
        return answer.to_string();
    }
    let answer = super::verification_gate::apply(mode, answer);
    let mut ledger = super::ledger::build(session_id, messages);
    if state.tasks.is_empty() && state.goal.is_none() {
        if let Err(error) = codetether_evidence_ledger::retained_scope::restore(&mut ledger) {
            return format!(
                "{answer}\n\nScope continuity could not be checked; the retained ledger was left intact: {error}"
            );
        }
    } else {
        ledger.items = super::task_scope::items(state);
    }
    super::ledger_persist::save(&ledger);
    super::writeback_persist::save(session_id, &ledger);
    if ledger.items.is_empty() {
        return answer;
    }
    let missing = super::ledger::unclassified_count(&ledger, &answer);
    if missing == 0 {
        return answer;
    }
    super::final_note::render(mode, &answer, session_id, missing)
}
