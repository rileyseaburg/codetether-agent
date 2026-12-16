//! Append events to a thread JSONL file.

use anyhow::{Context, Result};
use std::path::PathBuf;
use tokio::io::{AsyncWriteExt, BufWriter};

use super::{ThreadEvent, ThreadStore};

/// Buffered writer that keeps a single thread JSONL file handle open across
/// high-frequency streaming events instead of reopening on every token.
pub struct ThreadAppender {
    path: PathBuf,
    writer: BufWriter<tokio::fs::File>,
}

impl ThreadAppender {
    /// Serialize and buffer one event line without forcing an open/close cycle.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization or buffered writing fails.
    pub async fn append(&mut self, event: &ThreadEvent) -> Result<()> {
        let mut line = serde_json::to_vec(event).context("serialize thread event")?;
        line.push(b'\n');
        self.writer
            .write_all(&line)
            .await
            .with_context(|| format!("append thread event to {}", self.path.display()))
    }

    /// Flush all buffered event lines to the underlying file.
    ///
    /// # Errors
    ///
    /// Returns an error if flushing the buffered writer fails.
    pub async fn flush(&mut self) -> Result<()> {
        self.writer
            .flush()
            .await
            .with_context(|| format!("flush thread event log {}", self.path.display()))
    }
}

impl ThreadStore {
    /// Open a buffered append writer for one thread, creating parent directories once.
    ///
    /// # Errors
    ///
    /// Returns an error when the thread id is unsafe or the file cannot be opened.
    pub async fn open_appender(&self, thread_id: &str) -> Result<ThreadAppender> {
        let path = self.path_for(thread_id)?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .with_context(|| format!("create thread store directory {}", parent.display()))?;
        }
        let file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .await
            .with_context(|| format!("open thread event log {}", path.display()))?;
        Ok(ThreadAppender {
            path,
            writer: BufWriter::new(file),
        })
    }

    /// Append one event to its thread file.
    ///
    /// # Errors
    ///
    /// Returns an error when the thread id is unsafe, serialization fails, or
    /// the filesystem refuses the append.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # tokio::runtime::Runtime::new().unwrap().block_on(async {
    /// use codetether_thread_store::{ThreadEvent, ThreadStore};
    ///
    /// let store = ThreadStore::new("/tmp/codetether-threads");
    /// let event = ThreadEvent {
    ///     event_id: "event-1".into(),
    ///     thread_id: "thread-1".into(),
    ///     session_id: "session-1".into(),
    ///     turn_id: "turn-1".into(),
    ///     kind: "turn.started".into(),
    ///     timestamp_ms: 1,
    ///     payload: serde_json::json!({ "role": "user" }),
    /// };
    /// store.append(event).await.unwrap();
    /// # });
    /// ```
    pub async fn append(&self, event: ThreadEvent) -> Result<()> {
        let path = self.path_for(&event.thread_id)?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .with_context(|| format!("create thread store directory {}", parent.display()))?;
        }

        let mut line = serde_json::to_vec(&event).context("serialize thread event")?;
        line.push(b'\n');
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .await
            .with_context(|| format!("open thread event log {}", path.display()))?;
        file.write_all(&line)
            .await
            .with_context(|| format!("append thread event to {}", path.display()))
    }
}
