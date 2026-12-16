//! DeepSeek SSE fixtures split across arbitrary transport boundaries.
use super::*;
use codetether_provider_core::{ContentPart, FinishReason};
use codetether_stream_drain::collect_stream_completion_with_events as collect;
use futures::stream;
use serde_json::{Value, json};

fn frame(delta: Value, reason: Option<&str>) -> String {
    let event = json!({"choices":[{"index":0,"delta":delta,"finish_reason":reason}]});
    format!("data: {event}\r\n\r\n")
}

fn split(wire: String) -> BoxStream<'static, StreamChunk> {
    decode(stream::iter(wire.into_bytes().into_iter().map(|b| Ok([b]))))
}

#[tokio::test]
async fn fragments_preserve_unicode_thinking_and_interleaved_tool_arguments() {
    let mut wire = ": keep-alive\r\n\r\n".to_owned();
    wire += &frame(
        json!({"role":"assistant","reasoning_content":"考える"}),
        None,
    );
    wire += &frame(json!({"content":"ready"}), None);
    wire += &frame(
        json!({"tool_calls":[
            {"index":0,"id":"a","function":{"name":"one","arguments":"{"}},
            {"index":1,"id":"b","function":{"name":"two","arguments":""}}
        ]}),
        None,
    );
    wire += &frame(
        json!({"tool_calls":[
            {"index":1,"function":{"arguments":"{}"}},
            {"index":0,"function":{"arguments":"\"x\":1}"}}
        ]}),
        None,
    );
    wire += &frame(json!({}), Some("tool_calls"));
    wire += "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":8,\"completion_tokens\":6,\"total_tokens\":14,\"prompt_cache_hit_tokens\":5,\"prompt_cache_miss_tokens\":3}}\n\ndata: [DONE]\n\n";
    let response = collect::<()>(split(wire), None).await.unwrap();
    assert_eq!(response.finish_reason, FinishReason::ToolCalls);
    assert_eq!(response.usage.total_tokens, 14);
    assert_eq!(response.usage.cache_read_tokens, Some(5));
    assert_eq!(response.usage.cache_write_tokens, Some(3));
    assert!(matches!(response.message.content.as_slice(),[
        ContentPart::Thinking{text:reason,..},ContentPart::Text{text},
        ContentPart::ToolCall{id:a,name:first,arguments:x,..},
        ContentPart::ToolCall{id:b,name:second,arguments:y,..}
    ] if reason=="考える" && text=="ready" && a=="a" && b=="b" && first=="one" && second=="two" && x==r#"{"x":1}"# && y=="{}"));
}

#[tokio::test]
async fn yields_before_end_and_ignores_data_after_done() {
    let first = frame(json!({"content":"one"}), None);
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    let mut stream = decode(receiver);
    sender.unbounded_send(Ok(first)).unwrap();
    let chunk = tokio::time::timeout(std::time::Duration::from_secs(1), stream.next())
        .await
        .unwrap();
    assert!(matches!(chunk,Some(StreamChunk::Text(t)) if t=="one"));
    sender
        .unbounded_send(Ok(
            frame(json!({}), Some("length")) + "data: [DONE]\n\ndata: invalid\n\n"
        ))
        .unwrap();
    assert!(matches!(
        stream.next().await,
        Some(StreamChunk::FinishReason(FinishReason::Length))
    ));
    assert!(matches!(
        stream.next().await,
        Some(StreamChunk::Done { usage: None })
    ));
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn broken_stream_never_completes_or_executes_partial_calls() {
    let start = frame(
        json!({"tool_calls":[{"index":0,"id":"a","function":{"name":"read","arguments":"{"}}]}),
        None,
    );
    for wire in [
        start.clone(),
        start.clone() + "data: [DONE]\n\n",
        start.clone() + &frame(json!({}), Some("length")) + "data: [DONE]\n\n",
        start.clone() + "data: malformed\n\ndata: [DONE]\n\n",
        start.clone()
            + "data: {\"error\":{\"type\":\"insufficient_balance_error\",\"message\":\"Insufficient Balance\"}}\n\ndata: [DONE]\n\n",
        frame(
            json!({"tool_calls":[{"index":1,"function":{"arguments":"{}"}}]}),
            None,
        ),
        frame(json!({"content":"partial"}), Some("stop")),
    ] {
        let events: Vec<_> = split(wire).collect().await;
        assert!(matches!(events.last(), Some(StreamChunk::Error(_))));
        assert!(!events.iter().any(|e| matches!(e, StreamChunk::Done { .. })));
    }
}
