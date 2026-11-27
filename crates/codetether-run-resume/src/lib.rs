//! Resumable CLI prompt loops and exhaustion checkpoints.
//!
//! [execute_prompt_with_resume] runs the initial prompt and up to the configured
//! number of resume attempts. The event variant loads providers once first.
//! [RunSession] supplies native prompt execution and checkpoint storage.
//! Budget outcomes remain explicit in each session result.
mod checkpoint;
mod events;
mod host;
mod plain;
mod plan;
pub use checkpoint::{persist_exhaustion_checkpoint, resume_plan, should_checkpoint};
pub use codetether_run_checkpoint::RunCheckpoint;
pub use events::execute_prompt_with_resume_events;
pub use host::RunSession;
pub use plain::execute_prompt_with_resume;
pub use plan::{RunResumePlan, validate_auto_continue};

mod selection;
mod selection_last;
mod source;
pub use selection::select_session;
pub use source::SessionSource;
