//! Release queued arbitration when the inherited execution is paused.
pub(crate) async fn paused(session: &str) -> anyhow::Result<()> {
    let Some(control) = crate::control::bound(session)? else {
        return std::future::pending().await;
    };
    loop {
        anyhow::ensure!(!control.is_cancelled(), "REVIEW_PARENT_CANCELLED");
        if control.is_paused() {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}
