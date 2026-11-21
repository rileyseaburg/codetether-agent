//! Unix domain socket channel construction and Workload API metadata header.

use anyhow::{Context, Result};
use hyper_util::rt::TokioIo;
use std::{path::Path, time::Duration};
use tokio::net::UnixStream;
use tonic::{
    Request,
    metadata::MetadataValue,
    transport::{Channel, Endpoint, Uri},
};
use tower::service_fn;

pub(super) async fn channel(socket: &Path) -> Result<Channel> {
    let target = socket.to_path_buf();
    Endpoint::from_static("http://[::]:50051")
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(15))
        .connect_with_connector(service_fn(move |_: Uri| {
            let path = target.clone();
            async move { Ok::<_, std::io::Error>(TokioIo::new(UnixStream::connect(path).await?)) }
        }))
        .await
        .with_context(|| {
            format!(
                "Could not connect to SPIRE Workload API socket at {}",
                socket.display()
            )
        })
}

pub(super) fn workload_request<T>(message: T) -> Request<T> {
    let mut request = Request::new(message);
    request
        .metadata_mut()
        .insert("workload.spiffe.io", MetadataValue::from_static("true"));
    request
}
