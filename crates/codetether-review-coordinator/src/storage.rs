//! Short blocking transactions; verification must run outside their closures.
use anyhow::Result;
use codetether_goal_core::{
    TaskEvent, TaskLog, TaskState,
    review::{ReviewEvent, ReviewRecord},
};
pub(crate) fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
pub(crate) async fn edit<T: Send + 'static>(
    log: &TaskLog,
    operation: impl FnOnce(&TaskState) -> Result<(T, Option<ReviewRecord>)> + Send + 'static,
) -> Result<T> {
    let log = log.clone();
    tokio::task::spawn_blocking(move || {
        let _timer = crate::telemetry::Timer::start(crate::telemetry::Measure::Journal);
        let result = log.transaction_blocking(|events| {
            let state = TaskState::from_log(events);
            anyhow::ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
            let (value, record) = operation(&state)?;
            Ok((
                value,
                record.map(|record| TaskEvent::TaskReview(ReviewEvent::new(record))),
            ))
        });
        if result.is_err() {
            crate::telemetry::increment(crate::telemetry::Counter::StorageError);
        }
        result
    })
    .await?
}
pub(crate) use crate::storage_update::update;
