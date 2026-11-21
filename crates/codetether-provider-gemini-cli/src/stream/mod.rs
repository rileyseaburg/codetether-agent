//! SSE streaming over `:streamGenerateContent?alt=sse`.
use crate::{GeminiCliProvider, headers, request};
use anyhow::{Context, Result};
use codetether_provider_core::{CompletionRequest, StreamChunk, Usage};
use futures::StreamExt;
use futures::stream::BoxStream;
use uuid::Uuid;

mod parse;

pub use parse::parse_sse_data;

pub(crate) async fn complete_stream(
    provider: &GeminiCliProvider,
    req: CompletionRequest,
) -> Result<BoxStream<'static, StreamChunk>> {
    let token = provider.valid_access_token().await?;
    let user_data = provider.ensure_user_data(&token, &req.model).await?;
    let hdrs = headers::build_headers(&token, &req.model)?;
    let prompt_id = Uuid::new_v4().to_string();
    let body = request::build_body(
        &req,
        &prompt_id,
        Some(&user_data.project_id),
        Some(&provider.session_id),
    );
    let url = provider.method_url("streamGenerateContent");
    let resp = provider
        .client
        .post(&url)
        .query(&[("alt", "sse")])
        .headers(hdrs)
        .json(&body)
        .send()
        .await
        .context("Failed to send Gemini CLI streamGenerateContent request")?;
    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Gemini CLI streaming API error ({status}): {text}");
    }
    let byte_stream = resp.bytes_stream();
    let s = futures::stream::unfold(StreamState::new(byte_stream), |state| async move {
        state.next_chunk().await
    });
    Ok(Box::pin(s))
}

struct StreamState<S> {
    inner: S,
    buf: String,
    pending: std::collections::VecDeque<StreamChunk>,
    last_usage: Option<Usage>,
    finished: bool,
}

impl<S> StreamState<S>
where
    S: futures::Stream<Item = std::result::Result<bytes::Bytes, reqwest::Error>> + Unpin,
{
    fn new(inner: S) -> Self {
        Self {
            inner,
            buf: String::new(),
            pending: std::collections::VecDeque::new(),
            last_usage: None,
            finished: false,
        }
    }

    async fn next_chunk(mut self) -> Option<(StreamChunk, Self)> {
        loop {
            if let Some(chunk) = self.pending.pop_front() {
                return Some((chunk, self));
            }
            if self.finished {
                return None;
            }
            match self.inner.next().await {
                Some(Ok(bytes)) => {
                    self.buf.push_str(&String::from_utf8_lossy(&bytes));
                    self.drain_events();
                }
                Some(Err(err)) => {
                    self.finished = true;
                    return Some((StreamChunk::Error(err.to_string()), self));
                }
                None => {
                    self.flush_remaining();
                    self.finished = true;
                    self.pending.push_back(StreamChunk::Done {
                        usage: self.last_usage.take(),
                    });
                }
            }
        }
    }

    fn drain_events(&mut self) {
        while let Some(idx) = self.buf.find("\n\n").or_else(|| self.buf.find("\r\n\r\n")) {
            let sep_len = if self.buf[idx..].starts_with("\r\n\r\n") {
                4
            } else {
                2
            };
            let event = self.buf[..idx].to_string();
            self.buf.drain(..idx + sep_len);
            self.push_event(&event);
        }
    }

    fn flush_remaining(&mut self) {
        let rem = std::mem::take(&mut self.buf);
        if !rem.trim().is_empty() {
            self.push_event(&rem);
        }
    }

    fn push_event(&mut self, event: &str) {
        let data: String = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:").map(str::trim))
            .collect::<Vec<_>>()
            .join("\n");
        if data.is_empty() {
            return;
        }
        let (chunks, usage) = parse::parse_sse_data(&data);
        if let Some(u) = usage {
            self.last_usage = Some(u);
        }
        self.pending.extend(chunks);
    }
}
