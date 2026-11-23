//! Synthetic run target shares the timeline's delivery barrier.
use super::{Arc, Delivery};
use codetether_a2a_http::worker::output::Target;
pub(super) fn new(server: String, delivery: Arc<Delivery>) -> Target {
    Target {
        client: reqwest::Client::new(),
        server,
        token: None,
        worker_id: "worker".into(),
        task_id: "task".into(),
        run_id: "run".into(),
        delivery,
    }
}
