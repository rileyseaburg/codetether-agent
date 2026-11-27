//! Preserve the mapper's separate task-review interpretation in run JSONL.
use super::event::RunEvent;
use anyhow::Result;
use codetether_thread_store::ThreadEvent;
use serde::Serialize;
use serde_json::Value;
use std::io::Write;

#[derive(Serialize)]
struct Completion<'a, 'event> {
    #[serde(flatten)]
    event: &'a RunEvent<'event>,
    task_review: &'a Value,
}

pub(super) fn write<W: Write>(
    writer: W,
    event: &RunEvent<'_>,
    source: &ThreadEvent,
) -> Result<()> {
    if source.kind == "tool.completed"
        && let Some(task_review) = source.payload.get("task_review")
    {
        return super::writer::write_event(writer, &Completion { event, task_review });
    }
    super::writer::write_event(writer, event)
}