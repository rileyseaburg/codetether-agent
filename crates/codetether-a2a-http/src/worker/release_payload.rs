//! Worker task release payload.

use serde::Serialize;

#[derive(Serialize)]
pub struct Payload<'a> {
    pub task_id: &'a str,
    /// Server-issued identity of the run being completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<&'a str>,
    pub status: &'a str,
    pub result: Option<String>,
    pub error: Option<String>,
    pub session_id: Option<String>,
    pub diagnostics: Option<serde_json::Value>,
}
