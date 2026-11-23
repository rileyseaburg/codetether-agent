//! Claimed execution context binds callbacks to the server-issued run identity.
use super::{PhantomData, WorkerTaskRuntime};
pub(super) struct Native<'a, S, F> {
    pub(super) runtime: &'a WorkerTaskRuntime,
    pub(super) run_id: String,
    pub(super) sessions: S,
    pub(super) forage: PhantomData<fn() -> F>,
}
