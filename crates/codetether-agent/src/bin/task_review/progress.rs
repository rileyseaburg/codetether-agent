//! Best-effort helper telemetry on a separate pipe, never the verdict channel.
use codetether_tool_progress::{MetadataSink, with_metadata};
use std::future::Future;
use tokio::io::AsyncWriteExt;

pub(super) async fn run<T>(review: impl Future<Output = T>) -> T {
    let (sender, mut receiver) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
    let route = MetadataSink::new(move |value| {
        if value.get("verifier_progress").is_none() {
            return;
        }
        if let Ok(bytes) = serde_json::to_vec(&value)
            && bytes.len() <= 8000
        {
            let _ = sender.try_send(bytes);
        }
    });
    let write = async {
        let mut stderr = tokio::io::stderr();
        while let Some(bytes) = receiver.recv().await {
            let mut frame = b"CT_REVIEW_PROGRESS_V1 ".to_vec();
            frame.extend(bytes);
            frame.push(b'\n');
            if stderr.write_all(&frame).await.is_err() {
                break;
            }
        }
        // Losing telemetry must never cancel or fabricate the verdict.
        std::future::pending::<()>().await;
    };
    tokio::pin!(write);
    tokio::select! {
        result = with_metadata(Some(route), review) => result,
        () = &mut write => unreachable!("telemetry driver cannot finish"),
    }
}
