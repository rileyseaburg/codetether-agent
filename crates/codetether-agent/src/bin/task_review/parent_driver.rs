//! Drive fixed-size parent acknowledgments while the scoped review is polled.
use anyhow::{Result, ensure};
use codetether_session_control::{
    execution_proxy::{ExecutionProxy, ProxyOperation, ProxyRequest},
    proxy, proxy_wire,
};
use std::future::Future;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixStream,
    sync::mpsc,
};

pub(super) async fn run<T>(socket: UnixStream, review: impl Future<Output = T>) -> Result<T> {
    let (route, receiver) = ExecutionProxy::channel();
    let work = proxy::scope(Some(route), async {
        proxy::ready().await?;
        Ok::<T, anyhow::Error>(review.await)
    });
    tokio::select! {
        result = work => result,
        result = drive(socket, receiver) => {
            result?;
            anyhow::bail!("REVIEW_PARENT_CHANNEL_CLOSED")
        }
    }
}

async fn drive(mut socket: UnixStream, mut requests: mpsc::Receiver<ProxyRequest>) -> Result<()> {
    let mut sequence = 0_u64;
    while let Some(request) = requests.recv().await {
        sequence = sequence
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_CONTROL_SEQUENCE_OVERFLOW"))?;
        ensure!(sequence <= 4096, "REVIEW_CONTROL_REQUEST_LIMIT");
        let result = exchange(&mut socket, sequence, request.operation).await;
        let failed = result.is_err();
        let abandoned = request.reply.send(result).is_err();
        ensure!(!failed, "REVIEW_PARENT_EXCHANGE_FAILED: outcome_unknown");
        ensure!(!abandoned, "REVIEW_PARENT_ACK_ABANDONED: outcome_unknown");
    }
    Ok(())
}

async fn exchange(socket: &mut UnixStream, sequence: u64, operation: ProxyOperation) -> Result<()> {
    socket
        .write_all(&proxy_wire::encode(sequence, operation)?)
        .await?;
    let mut reply = [0; proxy_wire::ACK_BYTES];
    socket.read_exact(&mut reply).await?;
    proxy_wire::check_acknowledgment(&reply, sequence)
}

// The original owner timeout surrounds this future. No detached transport or
// replacement execution is created; dropping it closes the private endpoint.
// Acknowledgment failure discards the candidate verdict rather than permitting
// unchecked provider/tool work or falling back to local helper accounting.
