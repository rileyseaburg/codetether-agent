//! Byte-stream → [`StreamChunk`] driver for the raw reasoning stream.

use codetether_provider_core::StreamChunk;

use super::sse_lines::drain_lines;
#[path = "sse_transport.rs"]
mod transport;

/// Drive a byte stream into ordered [`StreamChunk`]s.
pub(super) fn drive(
    bytes: impl futures::Stream<Item = reqwest::Result<bytes::Bytes>> + Send + 'static,
) -> impl futures::Stream<Item = StreamChunk> + Send + 'static {
    use futures::StreamExt;
    let mut buffer = Vec::new();
    let mut produced = false;
    let mut usage = None;
    let mut ids = std::collections::HashMap::new();
    bytes.flat_map(move |result| {
        let mut out = Vec::new();
        match result {
            Ok(b) => {
                buffer.extend_from_slice(&b);
                drain_lines(&mut buffer, &mut produced, &mut usage, &mut ids, &mut out);
            }
            Err(e) => out.push(StreamChunk::Error(transport::message(&e))),
        }
        futures::stream::iter(out)
    })
}
