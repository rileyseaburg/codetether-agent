//! Remote journal operations never write or trust local projections.
use super::TaskLog;
use crate::TaskEvent;
use anyhow::{Result, bail, ensure};
use codetether_task_store_client::{Operation, Request, Response, Route, exchange};

impl TaskLog {
    pub(super) fn request(&self, action: Operation) -> Result<Response> {
        let socket = match &self.route {
            Route::Socket(socket) => socket,
            Route::Invalid(error) => bail!("task-store configuration: {error}"),
            Route::Local => bail!("local journal has no remote service"),
        };
        let path = std::path::absolute(&self.path)?;
        let key = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("non-UTF8 journal identity"))?;
        exchange(
            socket,
            &Request {
                key: key.into(),
                action,
            },
        )
    }
    pub(super) fn read_remote(&self) -> Result<Vec<TaskEvent>> {
        let events = self.request(Operation::Read)?.events;
        ensure!(
            !events.is_empty() || !self.path.try_exists()?,
            "TASK_STORE_MIGRATION_REQUIRED: import the existing journal before using protected storage"
        );
        events
            .into_iter()
            .map(|event| Ok(serde_json::from_value(event)?))
            .collect()
    }
    pub(super) fn append_remote(&self, event: &TaskEvent) -> Result<()> {
        // Refuse to silently replace an existing unimported local history.
        self.read_remote()?;
        self.request(Operation::Append {
            event: serde_json::to_value(event)?,
        })?;
        Ok(())
    }
}
