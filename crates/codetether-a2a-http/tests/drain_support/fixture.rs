//! Handles for controlling and observing the isolated HTTP fixture.
pub type Fixture = (
    codetether_a2a_http::worker::output::Target,
    tokio::sync::mpsc::UnboundedReceiver<&'static str>,
    std::sync::Arc<tokio::sync::Notify>,
    tokio::task::JoinHandle<()>,
);
