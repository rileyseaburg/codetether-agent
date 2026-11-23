//! Track accepted output requests through the task release boundary.
use std::sync::Mutex;
use tokio::sync::Notify;
mod drain;
mod permit;
mod track;
/// Per-run delivery barrier shared by callbacks and terminal release.
#[derive(Default)]
pub struct Delivery {
    state: Mutex<State>,
    changed: Notify,
}
#[derive(Default)]
struct State {
    closed: bool,
    pending: usize,
    failed: bool,
}
#[cfg(test)]
mod tests;
