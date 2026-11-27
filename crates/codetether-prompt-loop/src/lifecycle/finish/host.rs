use codetether_session_events::SessionEvent;
use std::future::Future;
use tokio::sync::mpsc;
/// Native persistence and final-answer services.
/// # Implementors
/// The runner supplies session storage, archival and evidence gating.
pub trait Host: Send {
    /// Snapshot carried by live events.
    type Snapshot: Send;
    /// Save session history before reporting completion.
    /// # Errors
    /// Propagates session persistence failures.
    fn save(&mut self) -> impl Future<Output = anyhow::Result<()>> + Send;
    /// Archive the session event stream using the existing best-effort policy.
    fn archive(&mut self) -> impl Future<Output = ()> + Send;
    /// Append the corrected answer without deleting the original response.
    /// Called only when the final-answer gate changes the answer, before save.
    /// # Errors
    /// Return an error if the correction cannot be retained; finalization must
    /// not report a durably finalized answer in that case.
    fn retain_final_text(&mut self, text: &str) -> anyhow::Result<()>;
    /// Optional completion-event sender.
    fn events(&self) -> Option<&mpsc::Sender<SessionEvent<Self::Snapshot>>>;
    /// Apply evidence checks to the trimmed final output.
    fn final_text(&self) -> String;
    /// Whether the gated text differs from text already sent to live clients.
    ///
    /// Return true to append the corrected answer before the turn-end event.
    /// Hosts without an earlier text stream retain the default false value.
    fn final_text_changed(&self, _text: &str) -> bool {
        false
    }
    /// Read the identifier for the completed session.
    fn session_id(&self) -> &str;
}
