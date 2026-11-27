#![cfg(unix)]
use codetether_task_store_client::{Operation, Request, exchange};
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
};

#[test]
fn remote_refusals_and_invalid_replies_are_errors() {
    for reply in [r#"{"events":[],"error":"permission denied"}"#, "not JSON"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("socket");
        let listener = UnixListener::bind(&path).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            stream.read_to_end(&mut request).unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
        });
        assert!(
            exchange(
                &path,
                &Request {
                    key: "/task".into(),
                    action: Operation::Read
                }
            )
            .is_err()
        );
        server.join().unwrap();
    }
}
