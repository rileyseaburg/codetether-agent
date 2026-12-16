//! HTTP execution and server error conversion.
//!
//! `DeepSeekProvider::open_stream` checks the HTTP status before passing
//! the response body to the incremental SSE decoder.
mod complete;
mod error;
mod map_error;
pub(crate) use error::DsErrorDetail;
