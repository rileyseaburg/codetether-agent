use crate::{outcome::TaskInner, preparation::session::SessionState, task_timeline};
pub(super) async fn finish<S: SessionState>(
    session: &mut S,
    task_id: &str,
    title: &str,
    context: &crate::task_config::TaskContext,
    mut status: &'static str,
    mut result: Option<String>,
    mut error: Option<String>,
    session_id: Option<String>,
    is_virtual_task: bool,
    timeline: &mut task_timeline::TaskTimeline,
) -> TaskInner {
    crate::finalization::finalize_task_result(
        crate::finalization::FinalizationWorkspace {
            directory: session.metadata().directory.as_deref(),
            provenance: session.metadata().provenance.as_ref(),
        },
        task_id,
        &mut status,
        &mut result,
        &mut error,
        is_virtual_task,
        timeline,
    )
    .await?;
    if status == "completed"
        && let Some(board_ctx) = crate::task_config::board_context::parse_board_context(
            &serde_json::Value::Object(context.metadata.clone()),
        )
        && let Some(pr_url) = crate::finalization::board_pr::ensure_pr_after_push(
            &board_ctx,
            title,
            result.as_deref().unwrap_or(""),
        )
        .await
    {
        result = Some(format!(
            "{}\n\nPull Request: {pr_url}",
            result.unwrap_or_default()
        ));
    }
    Ok((
        status,
        result,
        error,
        Some(session_id.unwrap_or_else(|| session.id().to_owned())),
    ))
}
