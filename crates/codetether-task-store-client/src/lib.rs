//! Protected task journal transport and root-owned routing configuration.
//!
//! Use [`Route::configured`] to select storage, then [`exchange`] for remote
//! operations. A configured but unavailable service never falls back to files.
mod config;
mod protocol;
mod response;
mod review;
mod review_notice;
mod review_observation;
mod review_result;
mod transport;
pub use config::Route;
pub use protocol::{Operation, Request};
pub use response::Response;
pub use review::{ReviewCapabilities, ReviewProtocol};
pub use review_notice::ReviewNotice;
pub use review_observation::ReviewObservation;
pub use review_result::{Completion, ReviewResult};
pub use transport::exchange;
