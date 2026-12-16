//! Drain live session events into thread storage and optional JSONL.

use super::SharedMapper;
use anyhow::Result;
use codetether_session_events::SessionEvent;
use codetether_thread_store::{ThreadAppender, ThreadEvent, ThreadStore};
use tokio::sync::mpsc;

pub(super) async fn run<S: Send + 'static>(
    mut rx: mpsc::Receiver<SessionEvent<S>>,
    mapper: SharedMapper,
    store: ThreadStore,
    jsonl: bool,
) -> Result<()> {
    let mut appender: Option<(String, ThreadAppender)> = None;
    while let Some(session_event) = rx.recv().await {
        let transient = session_event.is_verifier_progress();
        let events = mapper.lock().await.map_session_event(&session_event);
        for event in events {
            if transient {
                if jsonl {
                    codetether_run_jsonl::write_thread_event_to(std::io::stdout().lock(), &event)?;
                }
            } else {
                let needs_open = appender
                    .as_ref()
                    .is_none_or(|(thread_id, _)| thread_id != &event.thread_id);
                if needs_open {
                    if let Some((_, mut prev)) = appender.take() {
                        prev.flush().await?;
                    }
                    let next = store.open_appender(&event.thread_id).await?;
                    appender = Some((event.thread_id.clone(), next));
                }
                if let Some((_, writer)) = appender.as_mut() {
                    writer.append(&event).await?;
                    if should_flush(&event.kind) {
                        writer.flush().await?;
                    }
                }
                if jsonl {
                    codetether_run_jsonl::write_thread_event_to(std::io::stdout().lock(), &event)?;
                }
            }
        }
    }
    if let Some((_, mut writer)) = appender {
        writer.flush().await?;
    }
    Ok(())
}

fn should_flush(kind: &str) -> bool {
    !matches!(kind, "item.delta" | "item.reasoning.delta")
}

pub(super) async fn emit(store: &ThreadStore, event: &ThreadEvent, jsonl: bool) -> Result<()> {
    store.append(event.clone()).await?;
    if jsonl {
        codetether_run_jsonl::write_thread_event_to(std::io::stdout().lock(), event)?;
    }
    Ok(())
}
