//! Strict ordered JSONL reads; damaged governance is never silently skipped.
use super::TaskLog;
use crate::TaskEvent;
use anyhow::{Context, Result, ensure};

impl TaskLog {
    /// Read a consistent ordered journal, off the async executor.
    /// # Errors
    /// Returns lock, I/O, malformed/incomplete-event or remote-service errors.
    pub async fn read_all(&self) -> Result<Vec<TaskEvent>> {
        let log = self.clone();
        tokio::task::spawn_blocking(move || log.read_all_blocking()).await?
    }
    /// Read events without requiring a Tokio runtime.
    /// # Errors
    /// Returns lock, I/O or malformed/incomplete-event errors.
    pub fn read_all_blocking(&self) -> Result<Vec<TaskEvent>> {
        if self.is_remote() {
            return self.read_remote();
        }
        if !self.path.try_exists()? {
            return Ok(Vec::new());
        }
        self.transaction_blocking(|events| Ok((events.to_vec(), None)))
    }
    pub(super) fn read_local_unlocked(&self) -> Result<Vec<TaskEvent>> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => decode(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }
}

fn decode(text: &str) -> Result<Vec<TaskEvent>> {
    ensure!(
        text.is_empty() || text.ends_with('\n'),
        "goal journal has an incomplete final event"
    );
    let events: Vec<TaskEvent> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line)
                .with_context(|| format!("invalid goal journal event on line {}", index + 1))
        })
        .collect::<Result<_>>()?;
    let state = crate::TaskState::from_log(&events);
    ensure!(
        state.review_errors.is_empty(),
        "invalid review journal transition"
    );
    state.usage.ensure_valid()?;
    Ok(events)
}
