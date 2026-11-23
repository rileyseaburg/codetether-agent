//! Immutable identity and destination for one claimed run's output.
/// Request context captured when a claimed task starts execution.
#[derive(Clone)]
pub struct Target {
    /// HTTP transport used for this run.
    pub client: reqwest::Client,
    /// Control-plane base URL.
    pub server: String,
    /// Bearer credential, if configured.
    pub token: Option<String>,
    /// Registered worker identifier.
    pub worker_id: String,
    /// Task receiving output.
    pub task_id: String,
    /// Run identifier returned by the successful claim.
    pub run_id: String,
    /// Delivery barrier shared with the task timeline and terminal release.
    pub delivery: std::sync::Arc<codetether_a2a_worker_core::output_delivery::Delivery>,
}
