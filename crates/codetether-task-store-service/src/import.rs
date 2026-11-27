//! Explicit administrative migration; never exposed on the client socket.
use crate::Store;
use anyhow::{Result, ensure};
use codetether_goal_core::TaskEvent;
use std::{collections::HashSet, io::Write};

impl Store {
    /// Import a stopped session's exact historical journal without overwriting.
    /// # Arguments
    /// `uid` is the owning client, `key` its absolute journal path, `text` its JSONL.
    /// # Returns
    /// Creates one durable service-owned journal, preserving historical bytes.
    /// # Errors
    /// Rejects existing destinations, malformed/truncated history and duplicate tasks.
    pub fn import(&self, uid: u32, key: &str, text: &str) -> Result<()> {
        ensure!(text.ends_with('\n'), "incomplete or empty import");
        let mut tasks = HashSet::new();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            match serde_json::from_str::<TaskEvent>(line)? {
                TaskEvent::TaskAdded { id, .. } => {
                    ensure!(tasks.insert(id), "duplicate requirement in import");
                }
                TaskEvent::TaskStatus { id, .. } => {
                    ensure!(tasks.contains(&id), "unknown task in import");
                }
                _ => {}
            }
        }
        let path = self.path(uid, key)?;
        let parent = path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("missing store directory"))?;
        std::fs::create_dir_all(parent)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
}
