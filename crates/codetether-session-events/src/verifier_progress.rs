//! Narrow live-only classification; ordinary and mixed metadata stay durable.
use crate::SessionEvent;
impl<S> SessionEvent<S> {
    /// Identify an exclusively live version-one verifier progress envelope.
    ///
    /// This classifies transport persistence, not input trust or completion.
    /// Mixed metadata and unknown versions retain existing durable semantics.
    /// # Returns
    /// True only for a metadata object containing just the known envelope.
    /// # Examples
    /// ```
    /// use codetether_session_events::SessionEvent;
    /// let event = SessionEvent::<()>::ToolCallMetadata {
    ///     tool_call_id: "call".into(), name: "session_task".into(),
    ///     metadata: serde_json::json!({"verifier_progress": {"version": 1}}),
    /// };
    /// assert!(event.is_verifier_progress());
    /// ```
    pub fn is_verifier_progress(&self) -> bool {
        let Self::ToolCallMetadata { metadata, .. } = self else {
            return false;
        };
        metadata.as_object().is_some_and(|fields| {
            fields.len() == 1
                && fields
                    .get("verifier_progress")
                    .and_then(|envelope| envelope.get("version"))
                    .and_then(serde_json::Value::as_u64)
                    == Some(1)
        })
    }
}
