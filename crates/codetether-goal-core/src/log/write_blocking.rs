//! Synchronous journal writes use the shared read/check/append transaction.
use super::TaskLog;
use crate::TaskEvent;
use anyhow::{Context, Result};
use std::io::Write;

impl TaskLog {
    /// Append one event under the local journal lock or through its service.
    /// # Errors
    /// Returns lock, validation, serialization, service or durable-write errors.
    pub fn append_blocking(&self, event: &TaskEvent) -> Result<()> {
        if self.is_remote() {
            return self.append_remote(event);
        }
        self.transaction_blocking(|_| Ok(((), Some(event.clone()))))
    }

    pub(super) fn append_local_unlocked(&self, event: &TaskEvent) -> Result<()> {
        let new_file = !self.path.try_exists()?;
        let mut line = serde_json::to_string(event).context("serialize task event")?;
        line.push('\n');
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .with_context(|| format!("open {} for append", self.path.display()))?;
        file.write_all(line.as_bytes())?;
        file.sync_data()?;
        #[cfg(unix)]
        if new_file {
            let parent = self
                .path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(std::path::Path::new("."));
            std::fs::File::open(parent)?.sync_all()?;
        }
        #[cfg(not(unix))]
        let _ = new_file;
        Ok(())
    }
}
