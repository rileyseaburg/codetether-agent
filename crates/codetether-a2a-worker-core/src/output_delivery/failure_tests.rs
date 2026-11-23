use super::*;
#[tokio::test]
async fn failed_and_panicked_deliveries_prevent_release() {
    let failed = Arc::new(Delivery::default());
    failed.track(async { anyhow::bail!("no receipt") }).unwrap();
    assert!(failed.drain(Duration::from_secs(1)).await.is_err());
    let panicked = Arc::new(Delivery::default());
    panicked
        .track(async { panic!("request panicked") })
        .unwrap();
    assert!(panicked.drain(Duration::from_secs(1)).await.is_err());
}
#[tokio::test]
async fn capacity_is_bounded_and_overflow_is_not_silently_lost() {
    let delivery = Arc::new(Delivery::default());
    for _ in 0..64 {
        delivery.track(std::future::pending()).unwrap();
    }
    assert!(delivery.track(async { Ok(()) }).is_err());
    assert!(delivery.state.lock().unwrap().failed);
    assert_eq!(delivery.state.lock().unwrap().pending, 64);
}
