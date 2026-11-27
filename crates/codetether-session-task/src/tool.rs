//! Construction for the session work-item tool.

use crate::Host;
use std::marker::PhantomData;

/// Session work-item tool bound to application session/verifier services.
///
/// # Examples
/// ```
/// fn construct<H:codetether_session_task::Host>()->codetether_session_task::SessionTaskTool<H> {
///     codetether_session_task::SessionTaskTool::new()
/// }
/// ```
pub struct SessionTaskTool<H: Host> {
    pub(crate) review_v2: bool,
    pub(crate) review_wait: Option<std::time::Duration>,
    host: PhantomData<fn() -> H>,
}

impl<H: Host> Default for SessionTaskTool<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H: Host> SessionTaskTool<H> {
    /// Construct a session task tool.
    pub fn new() -> Self {
        Self {
            review_v2: false,
            review_wait: None,
            host: PhantomData,
        }
    }
}
