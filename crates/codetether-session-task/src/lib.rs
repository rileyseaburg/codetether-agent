//! Work-item events and backward-compatible goal actions for a session journal.
//!
//! [SessionTaskTool] validates tool input and appends events to the shared goal
//! journal. Its [Host] resolves application session paths and invokes the
//! independent goal verifier for legacy completion requests.
mod budget;
mod contract_input;
mod dispatch;
mod handlers;
mod host;
mod integration;
mod params;
mod review_context;
mod review_dispatch;
mod review_remote;
mod review_request;
mod review_response;
mod review_wait;
mod review_wait_failure;
mod review_wait_reply;
mod review_wire;
mod schema;
mod schema_v2;
mod submission;
mod submission_scope;
mod tool;
mod tool_description;
mod tool_impl;
mod tool_v2;
mod tool_wait;
pub use budget::refusal as budget_refusal;
pub use host::Host;
pub use integration::{dispatch, list_tasks};
pub use review_context::{ReviewAuthority, ReviewContext};
pub use schema::value as schema_value;
pub use submission::ReviewSubmission;
pub use submission_scope::with_review_submission;
pub use tool::SessionTaskTool;
