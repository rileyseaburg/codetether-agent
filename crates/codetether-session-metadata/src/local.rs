//! Small local inference checkpoint. Evidence stays in the session transcript.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

/// State saved before a local coding request and when tools finish.
///
/// # Examples
/// ```
/// let state = codetether_session_metadata::LocalCheckpoint::default();
/// assert!(!state.interrupted);
/// ```
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalCheckpoint {
    /// Provider-qualified model for which the tool selection was made.
    pub target: String,
    /// Workspace at the last boundary. A changed workspace invalidates the snapshot.
    pub workspace: PathBuf,
    /// True until the loop accepts a final answer.
    pub interrupted: bool,
    /// Absolute transcript length at the boundary.
    pub messages: usize,
    /// Extra tool names, in stable advertisement order. Never grants access.
    pub tools: Vec<String>,
    /// Relative touched paths and observed sizes and modification times in nanoseconds.
    pub files: BTreeMap<String, Option<(u64, u128)>>,
    /// Number of command handles outstanding. IDs cannot survive a process restart.
    pub pending: usize,
}
