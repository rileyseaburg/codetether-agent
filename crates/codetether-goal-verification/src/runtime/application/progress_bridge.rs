//! Bounded event ingestion runs in the caller future, not a detached consumer.
use codetether_swarm_core::SwarmEvent;
use codetether_verifier_state::observation::ProgressReporter;
use std::future::Future;
use tokio::sync::mpsc;

pub(super) async fn run<T>(
    progress: ProgressReporter,
    mut events: mpsc::Receiver<SwarmEvent>,
    work: impl Future<Output = T>,
) -> T {
    tokio::pin!(work);
    let mut open = true;
    loop {
        tokio::select! {
            result = &mut work => {
                // Preserve already-delivered final tool events without waiting on senders.
                for _ in 0..64 {
                    let Ok(event) = events.try_recv() else { break; };
                    super::progress::record(&progress, event);
                }
                return result;
            }
            event = events.recv(), if open => match event {
                Some(event) => super::progress::record(&progress, event),
                None => open = false,
            },
        }
    }
}
