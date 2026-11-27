//! Bounded round-robin session scheduling with cancellation-safe slot ownership.
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use tokio::sync::Notify;
mod acquire;
mod guard;
mod state;
pub(crate) use guard::Permit;

pub(crate) struct FairSlots(Arc<Inner>);
struct Inner {
    state: Mutex<State>,
    changed: Notify,
}
struct State {
    available: usize,
    next: u64,
    sessions: VecDeque<Session>,
}
struct Session {
    name: String,
    tickets: VecDeque<u64>,
}
impl FairSlots {
    pub(crate) fn new(capacity: usize) -> Self {
        Self(Arc::new(Inner {
            state: Mutex::new(State {
                available: capacity,
                next: 1,
                sessions: VecDeque::new(),
            }),
            changed: Notify::new(),
        }))
    }
}
