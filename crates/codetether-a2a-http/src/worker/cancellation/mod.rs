//! Run-bound cancellation discovery and explicit stop acknowledgment.
//!
//! Parse a discovery or heartbeat row with [Request::from_run]. Only call
//! [acknowledge] after the matching execution and its children have stopped and
//! all accepted output has drained. Discovery alone never authorizes an ack.
mod acknowledge;
mod parse;
mod receipt;
#[cfg(test)]
mod receipt_tests;
mod request;
pub use acknowledge::acknowledge;
pub use request::Request;
mod discovery;
mod discovery_page;
#[cfg(test)]
mod malformed_tests;
#[cfg(test)]
mod test_peer;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transport_tests;
pub use discovery::discover;
#[cfg(test)]
mod discovery_peer;
#[cfg(test)]
mod discovery_tests;

#[cfg(test)]
mod discovery_rejection_tests;
