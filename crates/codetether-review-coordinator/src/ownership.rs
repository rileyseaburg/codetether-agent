//! Per-journal process ownership, released on exit, not client disconnect.
use crate::Coordinator;
use anyhow::{Context, Result, ensure};
use codetether_goal_core::TaskLog;
impl Coordinator {
    pub(crate) async fn own(&self, log: &TaskLog) -> Result<()> {
        ensure!(!log.is_remote(), "REVIEW_REMOTE_AUTHORITY_REQUIRED");
        let mut owners = self.0.owners.lock().await;
        if owners.contains_key(log.path()) {
            return Ok(());
        }
        let path = log.path().with_extension("review-owner.lock");
        let file = tokio::task::spawn_blocking(move || -> Result<std::fs::File> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let file = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(path)?;
            fs2::FileExt::try_lock_exclusive(&file).context("REVIEW_OWNER_BUSY")?;
            Ok(file)
        })
        .await??;
        owners.insert(log.path().into(), file);
        Ok(())
    }
}
