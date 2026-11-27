//! Regression source only: heartbeat and cancellation follow the review lifetime.
use super::progress_watch;
use codetether_verifier_state::observation::{ObservationStore, ReviewStage};
use std::{sync::Arc, time::Duration};

#[tokio::test(start_paused = true)]
async fn pending_resolution_has_heartbeat_and_abort_stops_it() {
    let store = Arc::new(ObservationStore::default());
    let ticket = store.start();
    let progress = ticket.progress();
    let handle = tokio::spawn(async move {
        let _ticket = ticket;
        progress_watch::run(progress, std::future::pending::<()>()).await;
    });
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(5)).await;
    tokio::task::yield_now().await;
    let snapshot = store.latest().unwrap().progress;
    assert!(snapshot.heartbeat);
    assert!(snapshot.sequence > 1);
    assert_eq!(snapshot.stage, ReviewStage::ProviderResolution);
    handle.abort();
    assert!(handle.await.unwrap_err().is_cancelled());
    let terminal = store.latest().unwrap().progress;
    assert_eq!(terminal.stage, ReviewStage::Unavailable);
    tokio::time::advance(Duration::from_secs(10)).await;
    assert_eq!(store.latest().unwrap().progress, terminal);
}
