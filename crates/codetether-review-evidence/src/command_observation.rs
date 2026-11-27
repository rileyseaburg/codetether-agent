//! Sanitized invocation metadata captured by an independent execution runtime.
use crate::Digest;
use serde::{Deserialize, Serialize};

/// Observed exit state; timeouts and cancellation are not passing executions.
/// # Examples
/// `ExecutionExit::Code(0)` records a successful process, not task completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionExit {
    /// A non-process tool returned success.
    ToolSuccess,
    /// A process exited with this actual code.
    Code(i32),
    /// The tool or process failed without a process exit code.
    Failed,
    /// The execution exceeded its original deadline.
    TimedOut,
    /// Execution was cancelled; external side effects may be uncertain.
    Cancelled,
}

/// One actual tool/process invocation and its retained, sanitized output bytes.
/// # Examples
/// Capture empty stdout/stderr as artifacts too; missing output is not an empty output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandObservation {
    /// Runtime-owned tool identifier, without argument values or private reasoning.
    pub tool: String,
    /// Executable identity when this was a process; otherwise absent.
    pub program: Option<String>,
    /// Exact nonsecret invocation arguments authorized for retention.
    /// Secret-bearing invocations must not produce reusable observations.
    pub arguments: Vec<String>,
    /// Actual start time in Unix milliseconds, supplied by the runtime.
    pub started_at_ms: i64,
    /// Actual end time in Unix milliseconds, supplied by the runtime.
    pub finished_at_ms: i64,
    /// Observed exit state, not inferred from output text.
    pub exit: ExecutionExit,
    /// Immutable authorized stdout (or tool output) bytes.
    pub stdout: Digest,
    /// Immutable authorized stderr bytes, including an empty artifact if necessary.
    pub stderr: Digest,
}
