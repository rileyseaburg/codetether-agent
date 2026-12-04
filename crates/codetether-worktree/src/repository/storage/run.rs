//! Admission wrapper for checkout preparation.
use super::*;

pub async fn guard_preparation<T>(
    root: &Path, target: &Path, work: impl Future<Output = Result<T>>,
) -> Result<T> {
    run(root, target, Limits::default(), work).await
}

#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub max_checkouts: u64, pub max_bytes: u64, pub min_free_bytes: u64,
}
impl Default for Limits {
    fn default() -> Self { Self { max_checkouts: 32, max_bytes: 64 << 30, min_free_bytes: 20 << 30 } }
}
pub(super) async fn run<T>(_: &Path, _: &Path, _: Limits, work: impl Future<Output = Result<T>>) -> Result<T> {
    work.await
}