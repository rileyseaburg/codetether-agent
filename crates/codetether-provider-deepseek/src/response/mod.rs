//! Incremental DeepSeek chat completions.
//!
//! `decode` handles arbitrary HTTP byte boundaries and SSE framing. A single
//! `State` tracks tool identities and usage until the server sends [DONE].
mod envelope;
mod finish;
mod message;
mod parse;
mod usage;
use codetether_provider_core::StreamChunk;
use eventsource_stream::{EventStreamError, Eventsource};
use futures::{Stream, StreamExt, stream::BoxStream};
use parse::State;

pub(crate) fn decode<B: AsRef<[u8]> + Send + 'static>(
    bytes: impl Stream<Item = reqwest::Result<B>> + Send + 'static,
) -> BoxStream<'static, StreamChunk> {
    async_stream::stream! {
        let events = bytes.eventsource();
        futures::pin_mut!(events);
        let mut state = State::default();
        while let Some(event) = events.next().await {
            let data = match event {
                Ok(event) => event.data,
                Err(EventStreamError::Transport(err)) => {
                    yield StreamChunk::Error(format!("DeepSeek connection closed: {err}"));
                    return;
                }
                Err(_) => {
                    yield StreamChunk::Error("Malformed DeepSeek event stream".into());
                    return;
                }
            };
            if data.trim() == "[DONE]" {
                yield state.finish();
                return;
            }
            match state.parse(&data) {
                Ok(chunks) => for chunk in chunks { yield chunk; },
                Err(err) => {
                    yield StreamChunk::Error(err.to_string());
                    return;
                }
            }
        }
        yield StreamChunk::Error("DeepSeek stream closed before [DONE]".into());
    }
    .boxed()
}

#[cfg(test)]
mod tests;
