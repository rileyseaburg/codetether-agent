//! Parse board execution metadata into [`BoardTaskContext`] for lease and PR helpers.
use serde_json::{Value, json};
/// Board ticket execution metadata attached under `task.metadata.board`.
/// # Examples
/// ```
/// use codetether_a2a_worker_core::task_config::board_context::BoardTaskContext;
/// let ctx = BoardTaskContext { board_id: "b".into(), ticket_id: "t".into(),
///     ticket_key: "BRD-14".into(), claim_epoch: 1, claim_role: "worker".into(),
///     forgejo_repository: None, forgejo_branch: None, forgejo_pr_number: None };
/// assert_eq!(ctx.claim_epoch, 1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardTaskContext {
    pub board_id: String,
    pub ticket_id: String,
    pub ticket_key: String,
    pub claim_epoch: u64,
    pub claim_role: String,
    pub forgejo_repository: Option<String>,
    pub forgejo_branch: Option<String>,
    pub forgejo_pr_number: Option<u64>,
}

/// Parse required board fields; absent or invalid optional fields become `None`.
/// # Arguments
/// `metadata` is the task's metadata object, not the enclosing task envelope.
/// # Returns
/// `None` for missing/invalid required fields; otherwise the board context.
/// # Examples
/// ```
/// use codetether_a2a_worker_core::task_config::board_context::parse_board_context;
/// let m = serde_json::json!({"board": {"board_id":"b", "ticket_id":"t",
///     "ticket_key":"BRD-14", "claim_epoch":1, "claim_role":"worker"}});
/// assert_eq!(parse_board_context(&m).unwrap().ticket_id, "t");
/// ```
pub fn parse_board_context(metadata: &Value) -> Option<BoardTaskContext> {
    let board = metadata.get("board")?.as_object()?;
    let text = |key: &str| {
        board
            .get(key)?
            .as_str()
            .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
            .map(str::to_owned)
    };
    Some(BoardTaskContext {
        board_id: text("board_id")?,
        ticket_id: text("ticket_id")?,
        ticket_key: text("ticket_key")?,
        claim_role: text("claim_role")?,
        claim_epoch: board.get("claim_epoch")?.as_u64().filter(|&n| n > 0)?,
        forgejo_repository: text("forgejo_repository"),
        forgejo_branch: text("forgejo_branch"),
        forgejo_pr_number: board
            .get("forgejo_pr_number")
            .and_then(Value::as_u64)
            .filter(|&n| n > 0),
    })
}

impl BoardTaskContext {
    /// Return the ticket's heartbeat endpoint path.
    /// # Examples
    /// ```
    /// # use codetether_a2a_worker_core::task_config::board_context::parse_board_context;
    /// # let ctx = parse_board_context(&serde_json::json!({"board":{"board_id":"b","ticket_id":"t","ticket_key":"BRD-14","claim_epoch":1,"claim_role":"worker"}})).unwrap();
    /// assert_eq!(ctx.heartbeat_path(), "/v1/tickets/t/heartbeat");
    /// ```
    pub fn heartbeat_path(&self) -> String {
        format!("/v1/tickets/{}/heartbeat", self.ticket_id)
    }
    /// Return worker/epoch JSON, clamping `lease_seconds` to 60..=86400.
    /// # Examples
    /// ```
    /// # use codetether_a2a_worker_core::task_config::board_context::parse_board_context;
    /// # let ctx = parse_board_context(&serde_json::json!({"board":{"board_id":"b","ticket_id":"t","ticket_key":"BRD-14","claim_epoch":1,"claim_role":"worker"}})).unwrap();
    /// assert_eq!(ctx.heartbeat_payload("w", 0), serde_json::json!({"worker_id":"w","claim_epoch":1,"lease_seconds":60}));
    /// ```
    pub fn heartbeat_payload(&self, worker_id: &str, lease_seconds: u32) -> Value {
        json!({"worker_id": worker_id, "claim_epoch": self.claim_epoch, "lease_seconds": lease_seconds.clamp(60, 86400)})
    }
    /// Return the two Forgejo PR trailers identifying this ticket.
    /// # Examples
    /// ```
    /// # use codetether_a2a_worker_core::task_config::board_context::parse_board_context;
    /// # let ctx = parse_board_context(&serde_json::json!({"board":{"board_id":"b","ticket_id":"t","ticket_key":"BRD-14","claim_epoch":1,"claim_role":"worker"}})).unwrap();
    /// assert_eq!(ctx.pr_trailers(), "Ticket: BRD-14\nCodeTether-Ticket-ID: t");
    /// ```
    pub fn pr_trailers(&self) -> String {
        format!(
            "Ticket: {}\nCodeTether-Ticket-ID: {}",
            self.ticket_key, self.ticket_id
        )
    }
}
#[cfg(test)]
#[path = "board_context_tests.rs"]
mod tests;
