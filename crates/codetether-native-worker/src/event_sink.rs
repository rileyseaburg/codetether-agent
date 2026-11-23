//! Structured session-event sink lifecycle for worker task execution.

use crate::WorkerTaskRuntime;
use codetether_a2a_http::worker::output_callback as task_output;
use codetether_a2a_worker_core::events::sink as session_event_sink;

/// Install the structured event sink so tool execution emits typed
/// `tool.call` / `tool.result` events instead of flattened text.
///
/// # Arguments
/// * `runtime` - Worker services retained by the event delivery callback.
/// * `task_id` - Task that receives structured execution events.
/// * `run_id` - Run ID returned by the successful claim.
/// * `delivery` - Barrier shared with terminal release.
///
/// # Examples
/// ```no_run
/// # fn example(runtime: &codetether_native_worker::WorkerTaskRuntime) {
/// codetether_native_worker::event_sink::install_task_event_sink(runtime, "task-id", "run-id", Default::default());
/// # }
/// ```
pub fn install_task_event_sink(
    runtime: &WorkerTaskRuntime,
    task_id: &str,
    run_id: &str,
    delivery: std::sync::Arc<codetether_a2a_worker_core::output_delivery::Delivery>,
) {
    session_event_sink::install_sink(Some(task_output::build_event_sink(
        output_target(runtime, task_id, run_id, delivery),
        runtime.bus.clone(),
    )));
}

/// Clear the sink so a later task cannot stream into this one's transcript.
///
/// # Examples
/// ```no_run
/// codetether_native_worker::event_sink::clear_task_event_sink();
/// ```
pub fn clear_task_event_sink() {
    session_event_sink::install_sink(None);
}

pub(crate) fn output_target(
    runtime: &WorkerTaskRuntime,
    task_id: &str,
    run_id: &str,
    delivery: std::sync::Arc<codetether_a2a_worker_core::output_delivery::Delivery>,
) -> codetether_a2a_http::worker::output::Target {
    codetether_a2a_http::worker::output::Target {
        client: runtime.client.clone(),
        server: runtime.server.clone(),
        token: runtime.token.clone(),
        worker_id: runtime.worker_id.clone(),
        task_id: task_id.into(),
        run_id: run_id.into(),
        delivery,
    }
}
