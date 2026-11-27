//! Bounded concurrent connections; storage transactions own only short journal locks.
use super::connection;
use crate::{Store, review::CommandReviewer};
use std::{
    os::unix::net::UnixStream,
    sync::{Arc, Mutex, mpsc},
};

pub(super) fn workers(
    uid: u32,
    store: Store,
    reviewer: CommandReviewer,
) -> mpsc::SyncSender<UnixStream> {
    let (sender, receiver) = mpsc::sync_channel(32);
    let receiver = Arc::new(Mutex::new(receiver));
    let (store, reviewer) = (Arc::new(store), Arc::new(reviewer));
    for _ in 0..16 {
        let (receiver, store, reviewer) = (receiver.clone(), store.clone(), reviewer.clone());
        std::thread::spawn(move || {
            loop {
                let stream = match receiver.lock().unwrap().recv() {
                    Ok(stream) => stream,
                    Err(_) => return,
                };
                if let Err(error) = connection::handle(stream, uid, &store, reviewer.as_ref()) {
                    tracing::warn!(%error, "Task-store connection failed");
                }
            }
        });
    }
    sender
}
