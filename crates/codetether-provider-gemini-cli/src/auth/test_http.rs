//! Bounded loopback HTTP fixture capturing full form bodies, never real tokens.
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

pub(super) async fn serve(replies: Vec<&'static str>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        tokio::time::timeout(std::time::Duration::from_secs(10), async move {
            let mut requests = Vec::new();
            for body in replies {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut bytes = Vec::new();
                loop {
                    let mut buf = [0u8; 2048];
                    let read = stream.read(&mut buf).await.unwrap();
                    assert!(read > 0, "client closed an incomplete request");
                    bytes.extend_from_slice(&buf[..read]);
                    let text = String::from_utf8_lossy(&bytes);
                    if let Some((headers, content)) = text.split_once("\r\n\r\n") {
                        let length = headers.lines().find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().unwrap())
                        }).unwrap_or(0);
                        if content.len() >= length { break; }
                    }
                }
                requests.push(String::from_utf8(bytes).unwrap());
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                stream.write_all(response.as_bytes()).await.unwrap();
            }
            requests
        }).await.expect("OAuth fixture timed out")
    });
    (url, task)
}
