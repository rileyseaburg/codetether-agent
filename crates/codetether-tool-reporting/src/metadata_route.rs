//! Bind runtime-owned invocation identity to nonblocking metadata transport.
use codetether_session_events::SessionEvent;
use codetether_tool_progress::MetadataSink;
use tokio::sync::mpsc;
/// Create a fresh route for a single tool execution scope.
/// # Arguments
/// * `id` - Trusted invocation ID, never read from tool arguments.
/// * `name` - Runtime-resolved tool name.
/// * `tx` - Owning session's bounded event channel.
/// # Returns
/// A route that drops events on channel closure or backpressure.
/// # Examples
/// ```
/// let (tx, _rx) = tokio::sync::mpsc::channel::<codetether_session_events::SessionEvent<()>>(1);
/// let _route = codetether_tool_reporting::metadata_route("call", "session_task", &tx);
/// ```
pub fn metadata_route<S: Send + 'static>(
    id: &str,
    name: &str,
    tx: &mpsc::Sender<SessionEvent<S>>,
) -> MetadataSink {
    let (id, name, tx) = (id.to_owned(), name.to_owned(), tx.clone());
    MetadataSink::new(move |metadata| {
        let _ = tx.try_send(SessionEvent::ToolCallMetadata {
            tool_call_id: id.clone(),
            name: name.clone(),
            metadata,
        });
    })
}
