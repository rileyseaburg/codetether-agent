use super::Delivery;
use std::{sync::Arc, time::Duration};
#[path = "failure_tests.rs"]
mod failures;
#[tokio::test]
async fn drain_waits_for_ack_and_closes_admission() {
    let delivery = Arc::new(Delivery::default());
    let (ack, received) = tokio::sync::oneshot::channel();
    delivery
        .track(async move {
            received.await?;
            Ok(())
        })
        .unwrap();
    let drain = {
        let delivery = delivery.clone();
        tokio::spawn(async move { delivery.drain(Duration::from_secs(1)).await })
    };
    tokio::time::timeout(Duration::from_secs(1), async {
        while !delivery.state.lock().unwrap().closed {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(!drain.is_finished());
    assert!(delivery.track(async { Ok(()) }).is_err());
    ack.send(()).unwrap();
    drain.await.unwrap().unwrap();
    delivery.drain(Duration::from_secs(1)).await.unwrap();
}
#[tokio::test]
async fn timeout_remains_failure_after_the_request_finishes() {
    let delivery = Arc::new(Delivery::default());
    let (ack, received) = tokio::sync::oneshot::channel();
    delivery
        .track(async move {
            received.await?;
            Ok(())
        })
        .unwrap();
    assert!(delivery.drain(Duration::from_millis(1)).await.is_err());
    ack.send(()).unwrap();
    assert!(delivery.drain(Duration::from_secs(1)).await.is_err());
}
