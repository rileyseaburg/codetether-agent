//! Read complete bounded HTTP requests in cancellation lifecycle tests.
use std::io::Read;
pub(super) fn read(socket: &mut std::net::TcpStream) -> String {
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        socket.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
        assert!(bytes.len() < 16384);
    }
    let headers = String::from_utf8(bytes).unwrap();
    let length = headers
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(length <= 16384);
    let mut payload = vec![0; length];
    socket.read_exact(&mut payload).unwrap();
    headers + &String::from_utf8(payload).unwrap()
}
