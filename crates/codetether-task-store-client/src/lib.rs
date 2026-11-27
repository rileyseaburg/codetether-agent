//! Protected task journal transport and root-owned routing configuration.
//!
//! Use [`Route::configured`] to select storage, then [`exchange`] for remote
//! operations. A configured but unavailable service never falls back to files.
mod config;
mod protocol;
mod response;
mod review;
mod review_result;
mod review_observation;
mod transport;
mod review_notice;
pub use review_notice::ReviewNotice;
pub use config::Route;
pub use protocol::{Operation, Request};
pub use response::Response;
pub use review::{ReviewCapabilities, ReviewProtocol};
pub use review_result::{Completion, ReviewResult};
pub use review_observation::ReviewObservation;
pub use transport::exchange;