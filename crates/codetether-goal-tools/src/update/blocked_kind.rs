//! Authorization waits belong to a work item, not the goal lifecycle.
use codetether_tool_core::ToolResult;

pub(super) fn audit_required(reason: &str) -> Option<ToolResult> {
    Some(ToolResult::error(format!(
        "GOAL_BLOCKED_AUDIT_REQUIRED: {reason} Goal remains active; advance other requirements or investigate a concrete workaround."
    )))
}

pub(super) fn refusal(kind: Option<&str>) -> Option<ToolResult> {
    match kind {
        Some("external_outage" | "unavailable_dependency") => None,
        Some("authorization" | "task_local") => Some(ToolResult::error(
            "GOAL_BLOCKED_SCOPE_REFUSED: Authorization waits and task-local blockers cannot stop the whole goal. Keep the goal active, record the affected work item as waiting, prepare the exact recovery action, request genuinely required authorization using the available question/approval tool or an authorized configured push notification, email, or SMS channel, and continue all authorized work. Do not bypass permissions or spin on unchanged checks.",
        )),
        _ => Some(ToolResult::error(
            "GOAL_BLOCKED_KIND_REQUIRED: classify the blocker as external_outage, unavailable_dependency, authorization, or task_local. Independent opposition will check this classification.",
        )),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn expired_identity_requiring_admin_is_not_a_goal_blocker() {
        for kind in [
            Some("authorization"),
            Some("task_local"),
            None,
            Some("hard"),
        ] {
            assert!(super::refusal(kind).is_some());
        }
        assert!(super::refusal(Some("external_outage")).is_none());
    }
}
