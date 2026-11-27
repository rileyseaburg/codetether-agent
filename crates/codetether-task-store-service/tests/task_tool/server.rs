use codetether_task_store_client::{Request, Response};
use codetether_task_store_service::Store;
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
};

pub fn start(
    listener: UnixListener,
    store: Store,
    accepted: bool,
) -> std::thread::JoinHandle<Store> {
    std::thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut input = Vec::new();
            stream.read_to_end(&mut input).unwrap();
            let request: Request = serde_json::from_slice(&input).unwrap();
            let response = store
                .handle(1000, request, &crate::support::Review(accepted))
                .unwrap_or_else(|error| Response {
                    error: Some(error.to_string()),
                    ..Response::default()
                });
            stream
                .write_all(&serde_json::to_vec(&response).unwrap())
                .unwrap();
        }
        store
    })
}
