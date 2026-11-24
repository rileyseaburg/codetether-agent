/// Shared progress state readable by the heartbeat task.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TaskProgressState {
    pub task_id: Option<String>,
    /// Server-issued run identity for lease renewal.
    pub run_id: Option<String>,
    /// Claimed resume generation; never inferred for legacy servers.
    pub resume_attempt: Option<u32>,
    #[serde(skip)]
    pub(super) heartbeat_sequence: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub current_checkpoint: Option<String>,
    pub elapsed_secs: f64,
    pub remaining_secs: f64,
    pub budget_pct_used: f64,
    pub checkpoints_reached: Vec<String>,
    pub last_detail: Option<String>,
}

impl Default for TaskProgressState {
    fn default() -> Self {
        Self {
            task_id: None,
            run_id: None,
            resume_attempt: None,
            heartbeat_sequence: Default::default(),
            current_checkpoint: None,
            elapsed_secs: 0.0,
            remaining_secs: 0.0,
            budget_pct_used: 0.0,
            checkpoints_reached: Vec::new(),
            last_detail: None,
        }
    }
}

impl TaskProgressState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.task_id = None;
        self.run_id = None;
        self.resume_attempt = None;
        self.heartbeat_sequence = Default::default();
        self.current_checkpoint = None;
        self.checkpoints_reached.clear();
        self.last_detail = None;
    }
}
