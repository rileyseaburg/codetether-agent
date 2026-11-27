//! Bounded concurrent pipes; the owned child dies when review work is dropped.
use crate::review::CommandReviewer;
use anyhow::{Context, Result, ensure};
use std::process::Output;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub(super) async fn run(
    config: &CommandReviewer,
    input: &[u8],
    snapshot: Option<&std::path::Path>,
    execution: Option<&str>,
) -> Result<Output> {
    let mut command =
        tokio::process::Command::from(crate::review_spawn::command_in(config, snapshot));
    let channel = execution
        .map(|id| crate::review_control_pipe::Channel::attach(&mut command, id))
        .transpose()?;
    // Keep the existing timeout -> bwrap --die-with-parent chain. Killing the
    // wrapper ends the local PID namespace; remote request outcomes may differ.
    let mut child = command
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("TASK_VERIFIER_UNAVAILABLE: cannot start confined reviewer")?;
    let stdin = child.stdin.take();
    let mut stdout = child
        .stdout
        .take()
        .context("reviewer stdout missing")?
        .take(65_537);
    let stderr = child.stderr.take().context("reviewer stderr missing")?;
    let write = async {
        if let Some(channel) = channel {
            return channel.run(input).await;
        }
        let mut stdin = stdin.context("reviewer stdin missing")?;
        stdin.write_all(input).await?;
        stdin.shutdown().await?;
        drop(stdin);
        Ok::<_, anyhow::Error>(())
    };
    let read = async {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).await?;
        ensure!(bytes.len() <= 65_536, "TASK_VERIFIER_OUTPUT_TOO_LARGE");
        Ok::<_, anyhow::Error>(bytes)
    };
    let (_, stdout, ()) = tokio::try_join!(write, read, crate::review_progress_pipe::read(stderr))?;
    let status = child.wait().await?;
    Ok(Output {
        status,
        stdout,
        stderr: Vec::new(),
    })
}
