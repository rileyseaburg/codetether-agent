//! Immutable identity of one cancellation request and execution generation.
/// A cancellation bound to the task, run and resume attempt that observed it.
///
/// # Examples
/// ```
/// use codetether_a2a_http::worker::cancellation::Request;
/// let row = serde_json::json!({"task_id":"t","run_id":"r","resume_attempt":0,
///     "cancellation_request":{"id":"c","resume_attempt":0}});
/// let request = Request::from_run(&row, "t", "r", 0).unwrap().unwrap();
/// assert_eq!(request.id(), "c");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub(super) id: String,
    pub(super) task: String,
    pub(super) run: String,
    pub(super) attempt: u32,
}
impl Request {
    /// Return the server's immutable cancellation request identifier.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Return the task whose execution must stop.
    pub fn task(&self) -> &str {
        &self.task
    }
    /// Return the exact run that must stop.
    pub fn run(&self) -> &str {
        &self.run
    }
    /// Return the resume generation that must stop.
    pub fn resume_attempt(&self) -> u32 {
        self.attempt
    }
    pub(super) fn payload(&self) -> serde_json::Value {
        serde_json::json!({"task_id":self.task,"run_id":self.run,"cancellation_id":self.id})
    }
}
