//! Single-request HTTP fixture for GLM streaming tests.
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

pub(super) async fn receive(listener: TcpListener) -> Value {
    let mut socket = BufReader::new(listener.accept().await.unwrap().0);
    let mut length = None;
    loop {
        let mut line = String::new();
        assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
        if line.trim().is_empty() {
            break;
        }
        if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
            length = Some(value.trim().parse::<usize>().unwrap());
        }
    }
    let mut bytes = vec![0; length.unwrap()];
    socket.read_exact(&mut bytes).await.unwrap();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    let usage = serde_json::json!({"usage":{"completion_tokens":body["max_tokens"]}});
    let sse = "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"plan\"}}]}\n\n\
               data: {\"choices\":[{\"finish_reason\":\"length\"}]}\n\n";
    let reply = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{sse}data: {usage}\n\ndata: [DONE]\n\n"
    );
    socket.get_mut().write_all(reply.as_bytes()).await.unwrap();
    body
}
