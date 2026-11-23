//! Output callbacks retain the immutable identity of their claimed execution.
use super::output::{self, Target};
pub use codetether_a2a_worker_core::events::sink::EventSink;
use codetether_bus_core::AgentBus;
use std::sync::Arc;

/// Build a plain-text callback retaining the claimed run identity.
/// # Arguments
/// * `target` - Immutable claim identity and destination.
/// * `bus` - Local task activity bus.
/// # Returns
/// A thread-safe output callback; delivery errors are logged.
/// # Examples
/// ```no_run
/// # fn example(target: codetether_a2a_http::worker::output::Target, bus: std::sync::Arc<codetether_bus_core::AgentBus>) {
/// let callback = codetether_a2a_http::worker::output_callback::build_output_callback(target, bus);
/// callback("progress".into());
/// # }
/// ```
pub fn build_output_callback(
    target: Target,
    bus: Arc<AgentBus>,
) -> Arc<dyn Fn(String) + Send + Sync + 'static> {
    let sink = build_event_sink(target, bus);
    Arc::new(move |output| sink(output, None))
}
/// Build a structured-event callback retaining the claimed run identity.
/// # Arguments
/// * `target` - Immutable claim identity and destination.
/// * `bus` - Local task activity bus.
/// # Returns
/// A thread-safe event sink; delivery errors are logged without automatic retry.
/// # Examples
/// ```no_run
/// # fn example(target: codetether_a2a_http::worker::output::Target, bus: std::sync::Arc<codetether_bus_core::AgentBus>) {
/// let sink = codetether_a2a_http::worker::output_callback::build_event_sink(target, bus);
/// sink("progress".into(), None);
/// # }
/// ```
pub fn build_event_sink(target: Target, bus: Arc<AgentBus>) -> EventSink {
    Arc::new(move |text, event| {
        let target = target.clone();
        bus.handle("task-output").send(
            format!("task.{}", target.task_id),
            codetether_bus_core::BusMessage::TaskUpdate {
                task_id: target.task_id.clone(),
                state: codetether_a2a_core::TaskState::Working,
                message: Some(text.clone()),
            },
        );
        let delivery = Arc::clone(&target.delivery);
        if let Err(error) = delivery.track(async move {
            let result = output::send_with_event(&target, text, event).await.map(|_| ());
            if let Err(error) = &result {
                tracing::warn!(task_id = target.task_id, run_id = target.run_id, %error, "Task output delivery failed");
            }
            result
        }) { tracing::warn!(%error, "Task output admission failed"); }
    })
}
