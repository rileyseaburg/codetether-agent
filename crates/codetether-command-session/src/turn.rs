//! Release retained children when a controlled turn is cancelled or aborted.
use crate::Registry;
use std::sync::Arc;
/// Cancellation guard for one turn using a conversation's command registry.
/// Disarm after ordinary completion (including provider errors) to preserve handles.
/// # Examples
/// ```
/// use std::sync::Arc;
/// use codetether_command_session::{CommandTurn, Registry};
/// let commands = Arc::new(Registry::default());
/// CommandTurn::new(commands).disarm();
/// ```
pub struct CommandTurn(Option<Arc<Registry>>);
impl CommandTurn {
    /// Arm cancellation cleanup for `commands` until the turn completes normally.
    pub fn new(commands: Arc<Registry>) -> Self {
        Self(Some(commands))
    }
    /// Preserve command handles for the next turn after ordinary completion.
    pub fn disarm(mut self) {
        self.0 = None;
    }
}
impl Drop for CommandTurn {
    fn drop(&mut self) {
        if let Some(commands) = &self.0 {
            commands.cancel_all();
        }
    }
}
