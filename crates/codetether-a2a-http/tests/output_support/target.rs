//! Synthetic output target for the isolated test endpoint.
use codetether_a2a_http::worker::output::Target;
pub(super) fn new(address: std::net::SocketAddr) -> Target {
    Target {
        client: reqwest::Client::new(),
        server: format!("http://{address}"),
        token: Some("synthetic-token".into()),
        worker_id: "worker".into(),
        task_id: "task".into(),
        run_id: "first-run".into(),
        delivery: Default::default(),
    }
}
