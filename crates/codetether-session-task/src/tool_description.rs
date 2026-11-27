//! Tool semantics are selected by the embedding, never by model arguments.
pub(crate) fn value(review_v2: bool) -> &'static str {
    if review_v2 {
        "Manage work items, not the session goal. This tool uses task-review-v2. \
         task_status with status=done submits independent review; successful tool \
         execution is NOT task completion. Inspect completion: pending remains \
         unfinished, not_complete is not approval, and only complete attests the \
         current reviewed task revision. Keep the returned review_id; use \
         review_status to query and review_cancel to cancel. Poll no faster than \
         retry_after_ms (normally 1000ms). On an unknown submission outcome the \
         runtime must reuse the same request identity, not launch another job. \
         Supply concrete evidence in note. task_add and list retain their usual \
         meanings. Finishing tasks does not complete the session goal."
    } else {
        "Manage work items, not the session goal. Use create_goal/get_goal/edit_goal/update_goal \
         for the overall objective and completion criteria. Finishing tasks does not complete a goal. Actions: \
         `task_add` (content, id?, parent_id?), \
         `task_status` (id, status: pending|in_progress|done|blocked|cancelled, note?), \
         `list` (tasks only). Done requires an evidence note and independent verification against the saved task. Events are appended to the session's .tasks.jsonl."
    }
}
