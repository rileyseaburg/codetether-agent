//! Fixed operation and outcome domains; identifiers never become labels.
#[derive(Clone, Copy)]
pub(crate) enum Measure {
    Admission,
    Journal,
    Queue,
    Snapshot,
    Provider,
    Model,
    Tool,
    Receipt,
    Finalization,
    Total,
}
pub(super) const MEASURES: [Measure; 10] = [
    Measure::Admission,
    Measure::Journal,
    Measure::Queue,
    Measure::Snapshot,
    Measure::Provider,
    Measure::Model,
    Measure::Tool,
    Measure::Receipt,
    Measure::Finalization,
    Measure::Total,
];
impl Measure {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Admission => "admission",
            Self::Journal => "journal_transaction",
            Self::Queue => "queue",
            Self::Snapshot => "snapshot",
            Self::Provider => "provider_resolution",
            Self::Model => "model",
            Self::Tool => "tool",
            Self::Receipt => "receipt",
            Self::Finalization => "finalization",
            Self::Total => "total",
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum Counter {
    Rejected,
    Duplicate,
    Passed,
    Failed,
    Unavailable,
    Cancelled,
    Stale,
    Recovered,
    StorageError,
}
pub(super) const COUNTERS: [Counter; 9] = [
    Counter::Rejected,
    Counter::Duplicate,
    Counter::Passed,
    Counter::Failed,
    Counter::Unavailable,
    Counter::Cancelled,
    Counter::Stale,
    Counter::Recovered,
    Counter::StorageError,
];
impl Counter {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Rejected => "admission_rejected",
            Self::Duplicate => "duplicate_suppressed",
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Unavailable => "unavailable",
            Self::Cancelled => "cancelled",
            Self::Stale => "stale",
            Self::Recovered => "reconciled",
            Self::StorageError => "journal_transaction_error",
        }
    }
}
