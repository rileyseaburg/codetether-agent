//! JSON-RPC envelopes and errors, re-exported at the crate root.
//!
//! Use `JsonRpcRequest::new` to create a request and `JsonRpcResponse::success`
//! or `JsonRpcResponse::error` to respond using a string or signed integer ID.

mod error;
mod error_constructors;
mod notification;
mod request;
mod request_id;
mod response;
pub use error::JsonRpcError;
pub use notification::JsonRpcNotification;
pub use request::JsonRpcRequest;
pub use request_id::RequestId;
pub use response::JsonRpcResponse;
