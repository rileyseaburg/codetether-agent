//! Worker claim generations and attempts.
use super::{ReviewRecord, ReviewStatus as S};
use anyhow::{Result, ensure};

pub(super) fn update(old: &ReviewRecord, next: &mut ReviewRecord, lease: u64) -> Result<()> {
    if old.status == S::Queued && next.status == S::Running {
        let generation = old
            .lease_generation
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_LEASE_EXHAUSTED"))?;
        ensure!(lease == generation, "REVIEW_STALE_LEASE");
        next.lease_generation = generation;
        next.attempt = old
            .attempt
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_ATTEMPTS_EXHAUSTED"))?;
    } else {
        ensure!(lease == old.lease_generation, "REVIEW_STALE_LEASE");
    }
    Ok(())
}
