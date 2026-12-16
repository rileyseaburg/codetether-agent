//! Verify the actual streamed request body and the provider's length signal.
use super::*;
use crate::{FinishReason, StreamChunk};
use futures::StreamExt;
#[path = "glm_http.rs"]
mod http;
use http::receive;
use tokio::net::TcpListener;

#[tokio::test]
async fn glm_stream_sends_effective_limits_and_keeps_late_usage() {
    for limit in [2_000, 8_192, 16_384, 32_768, 65_536] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let provider = ZaiProvider::with_base_url(String::new(), endpoint).unwrap();
        let server = tokio::spawn(receive(listener));
        let mut request = crate::tests::request("Continue", limit);
        request.model = "glm-5.4".into();
        let stream = provider.complete_stream(request).await.unwrap();
        let chunks = stream.collect::<Vec<_>>().await;
        let body = server.await.unwrap();
        assert_eq!(body["max_tokens"], limit);
        assert_eq!(body["thinking"]["type"], "enabled");
        assert!(matches!(&chunks[..], [
            StreamChunk::Thinking(_),
            StreamChunk::FinishReason(FinishReason::Length),
            StreamChunk::Done {usage: Some(usage)}
        ] if usage.completion_tokens == limit));
    }
}
