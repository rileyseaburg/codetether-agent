//! Await explicit Unix process-group shutdown rather than only requesting it.
use crate::{Guard, platform};
use std::{io, time::Duration};
use tokio::process::Child;
impl Guard {
    /// Kill and wait for the owned Unix child and its configured process group.
    /// # Arguments
    /// `child` must be the still-owned child passed to `attach`, spawned after
    /// `configure`. `limit` bounds waiting after the termination signal.
    /// # Returns
    /// Unit only after reaping the child and observing that its group is gone.
    /// Processes that deliberately escape the group are outside this guarantee.
    /// # Errors
    /// Returns identity/configuration, signaling, wait or timeout errors. A timeout
    /// does not prove termination; the guard stays armed for drop cleanup.
    /// # Examples
    /// ```no_run
    /// # async fn example() -> std::io::Result<()> {
    /// let mut cmd = tokio::process::Command::new("sleep");
    /// cmd.arg("60");
    /// codetether_process_tree::configure(&mut cmd);
    /// let mut child = cmd.spawn()?;
    /// let mut guard = codetether_process_tree::Guard::attach(&child);
    /// guard.terminate_and_wait(&mut child, std::time::Duration::from_secs(5)).await?;
    /// # Ok(()) }
    /// ```
    pub async fn terminate_and_wait(
        &mut self,
        child: &mut Child,
        limit: Duration,
    ) -> io::Result<()> {
        let group = self.platform.signal_shutdown(child.id())?;
        tokio::time::timeout(limit, async {
            child.wait().await?;
            wait_stopped(group).await?;
            Ok::<(), io::Error>(())
        })
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "process group shutdown not confirmed",
            )
        })??;
        self.disarm();
        Ok(())
    }
}

pub(super) async fn wait_stopped(group: i32) -> io::Result<()> {
    while !platform::shutdown::stopped(group)? {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Ok(())
}
