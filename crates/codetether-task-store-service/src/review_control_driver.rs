//! Gate private helper steps and account observed usage before acknowledging.
use super::review_control_pipe::Channel;
use anyhow::{Context, Result, ensure};
use codetether_session_control::{execution_proxy::ProxyOperation, proxy_wire};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub(super) async fn run(mut channel: Channel, input: &[u8]) -> Result<()> {
    channel
        .socket
        .write_u32(u32::try_from(input.len())?)
        .await?;
    channel.socket.write_all(input).await?;
    let mut expected = 1_u64;
    loop {
        let mut bytes = [0; proxy_wire::REQUEST_BYTES];
        let count = channel.socket.read(&mut bytes[..1]).await?;
        if count == 0 {
            ensure!(expected > 1, "REVIEW_PARENT_PROTOCOL_NOT_NEGOTIATED");
            return Ok(());
        }
        channel
            .socket
            .read_exact(&mut bytes[1..])
            .await
            .context("REVIEW_PARENT_FRAME_TRUNCATED: outcome_unknown")?;
        let (sequence, operation) = proxy_wire::decode(&bytes)?;
        ensure!(
            sequence == expected && sequence <= 4096,
            "REVIEW_PARENT_SEQUENCE_INVALID: outcome_unknown"
        );
        ensure!(
            sequence != 1 || matches!(operation, ProxyOperation::Ready),
            "REVIEW_PARENT_INITIAL_GATE_REQUIRED"
        );
        let result = match operation {
            ProxyOperation::Ready => channel.control.wait_ready().await,
            // Retain usage even after a hold; the next Ready applies the hold.
            ProxyOperation::Usage(tokens) => {
                channel
                    .usage
                    .record(&channel.execution, sequence, tokens)
                    .await
            }
        };
        channel
            .socket
            .write_all(&proxy_wire::acknowledge(sequence, result.is_ok()))
            .await
            .context("REVIEW_PARENT_ACK_WRITE_FAILED: outcome_unknown")?;
        result.context("REVIEW_PARENT_OPERATION_FAILED: outcome_unknown")?;
        expected += 1;
    }
}

// Identity comes from the owner, never a frame. EOF also requires a separate
// valid stdout verdict. Lost external outcomes are never retried here.
