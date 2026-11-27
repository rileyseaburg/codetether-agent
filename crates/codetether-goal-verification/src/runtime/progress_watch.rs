//! Heartbeats share the review future's lifetime; no detached task survives it.
use codetether_verifier_state::observation::ProgressReporter;
use std::{future::Future, time::Duration};
use tokio::time::{Instant, MissedTickBehavior};

pub(super) async fn run<T>(progress: ProgressReporter, work: impl Future<Output = T>) -> T {
    let period = Duration::from_secs(5);
    let mut ticks = tokio::time::interval_at(Instant::now() + period, period);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    tokio::pin!(work);
    loop {
        tokio::select! {
            result = &mut work => return result,
            _ = ticks.tick() => progress.heartbeat(),
        }
    }
}
