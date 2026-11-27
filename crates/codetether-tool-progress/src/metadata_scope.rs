//! Future-local metadata routing with explicit absence and cancellation fencing.
use crate::MetadataSink;
use std::future::Future;
tokio::task_local! { static CURRENT: Option<MetadataSink>; }
struct Close(Option<MetadataSink>);
impl Drop for Close {
    fn drop(&mut self) {
        if let Some(sink) = &self.0 {
            sink.close();
        }
    }
}
/// Capture the current invocation route, without accepting a caller-supplied ID.
/// # Returns
/// None outside a routed scope, including explicitly unrouted nested calls.
/// # Examples
/// ```
/// assert!(codetether_tool_progress::current_metadata().is_none());
/// ```
pub fn current_metadata() -> Option<MetadataSink> {
    CURRENT.try_with(Clone::clone).ok().flatten()
}
/// Run a future with one trusted route, restoring any parent route afterwards.
/// # Arguments
/// * `sink` - Fresh route for this invocation; None masks a parent route.
/// * `future` - Work to poll in scope; spawned tasks do not inherit routing.
/// # Returns
/// The future's output. Return, unwind and cancellation invalidate route clones.
/// # Examples
/// ```
/// # tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(async {
/// codetether_tool_progress::with_metadata(None, async {
///     assert!(codetether_tool_progress::current_metadata().is_none());
/// }).await;
/// # });
/// ```
pub fn with_metadata<T>(
    sink: Option<MetadataSink>,
    future: impl Future<Output = T>,
) -> impl Future<Output = T> {
    let close = Close(sink.clone());
    async move {
        let _close = close;
        CURRENT.scope(sink, future).await
    }
}
