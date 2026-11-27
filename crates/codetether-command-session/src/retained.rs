//! Inspect outstanding commands without consuming their output.
use crate::Registry;
impl Registry {
    /// List handles whose final output has not yet been collected, in ID order.
    pub fn pending(&self) -> Vec<u64> {
        let mut ids: Vec<_> = self
            .sessions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .keys()
            .copied()
            .collect();
        ids.sort_unstable();
        ids
    }
    /// Release all retained commands; dropping their process guards stops them.
    /// Callers must first drop any in-flight tool future holding a command handle.
    pub fn cancel_all(&self) {
        self.sessions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }
    /// Instructions to finish collecting command output before ending a turn.
    /// Returns `None` when every command result has been consumed.
    pub fn continuation(&self) -> Option<String> {
        let ids = self.pending();
        if ids.is_empty() {
            return None;
        }
        Some(format!(
            "Command sessions {ids:?} still have uncollected results. A status reply does not complete the work. Continue using write_stdin with these existing session IDs to collect output and exit status; do not restart the commands. If the user explicitly asked to stop, terminate the commands and collect their exit status before finishing."
        ))
    }
}
impl std::fmt::Debug for Registry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registry")
            .field("pending", &self.pending())
            .finish()
    }
}
