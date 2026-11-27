//! Owner-bound duplex channel carried through the confined helper's stdin.
use anyhow::{Context, Result, ensure};
use codetether_session_control::{ControlHandle, usage};
use std::sync::Arc;

pub(super) struct Channel {
    #[cfg(unix)]
    pub socket: tokio::net::UnixStream,
    pub control: ControlHandle,
    pub usage: Arc<dyn usage::Recorder>,
    pub execution: String,
}

impl Channel {
    pub(super) fn attach(command: &mut tokio::process::Command, execution: &str) -> Result<Self> {
        let control = ControlHandle::current().context("REVIEW_PARENT_CONTROL_REQUIRED")?;
        ensure!(
            control.session_id().is_some(),
            "REVIEW_ATTACHED_CONTROL_REQUIRED"
        );
        let usage = usage::current().context("REVIEW_PARENT_ACCOUNTING_REQUIRED")?;
        ensure!(!execution.is_empty(), "REVIEW_EXECUTION_ID_REQUIRED");
        #[cfg(unix)]
        {
            use std::os::{fd::OwnedFd, unix::net::UnixStream};
            let (parent, child) = UnixStream::pair()?;
            parent.set_nonblocking(true)?;
            let descriptor: OwnedFd = child.into();
            command.stdin(std::process::Stdio::from(descriptor));
            command.arg("--parent-control-v1");
            Ok(Self {
                socket: tokio::net::UnixStream::from_std(parent)?,
                control,
                usage,
                execution: execution.to_owned(),
            })
        }
        #[cfg(not(unix))]
        {
            let _ = (command, control, usage);
            anyhow::bail!("REVIEW_PARENT_TRANSPORT_UNSUPPORTED")
        }
    }

    pub(super) async fn run(self, input: &[u8]) -> Result<()> {
        #[cfg(unix)]
        {
            super::review_control_driver::run(self, input).await
        }
        #[cfg(not(unix))]
        {
            let _ = (self, input);
            anyhow::bail!("REVIEW_PARENT_TRANSPORT_UNSUPPORTED")
        }
    }
}
