//! Run-bound cancellation discovery and explicit stop acknowledgment.
//!
//! Parse a discovery or heartbeat row with [Request::from_run]. Only call
//! [acknowledge] after the matching execution and its children have stopped and
//! all accepted output has drained. Discovery alone never authorizes an ack.
mod acknowledge;
mod parse;
mod request;
pub use acknowledge::acknowledge;
pub use request::Request;
#[cfg(test)]
mod malformed_tests;
#[cfg(test)]
mod test_peer;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transport_tests;
