//! Inherit existing runtime authority; never create an independent run control.
use anyhow::{Result, ensure};
use codetether_session_control::ControlHandle;

pub(crate) fn bound(session: &str) -> Result<Option<ControlHandle>> {
    let control = ControlHandle::current();
    if let Some(control) = &control {
        ensure!(
            control.session_id() == Some(session),
            "REVIEW_CONTROL_OWNER_MISMATCH"
        );
    }
    Ok(control)
}

pub(crate) fn admit(session: &str) -> Result<()> {
    if let Some(control) = bound(session)? {
        ensure!(!control.is_cancelled(), "REVIEW_PARENT_CANCELLED");
    }
    Ok(())
}

pub(crate) async fn ready(session: &str) -> Result<()> {
    if let Some(control) = bound(session)? {
        control.wait_ready().await?;
    }
    Ok(())
}
