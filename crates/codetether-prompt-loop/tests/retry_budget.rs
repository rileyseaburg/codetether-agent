mod retry_support;
use codetether_prompt_loop::completion::recover;
use retry_support::RetryHost;

#[tokio::test(start_paused = true)]
async fn repeated_server_delays_exhaust_the_retry_budget() {
    let mut host = RetryHost::new();
    let error = anyhow::anyhow!("busy [retry_after_seconds=1]");
    for expected in 1..=3 {
        assert!(recover(&mut host, 1, &error).await.unwrap());
        assert_eq!(host.attempt.upstream_retries, expected);
    }
    assert!(!recover(&mut host, 1, &error).await.unwrap());
    assert_eq!(host.failures, 3);
}

#[tokio::test(start_paused = true)]
async fn delayed_and_ordinary_failures_share_one_budget() {
    let mut host = RetryHost::new();
    assert!(
        recover(&mut host, 1, &anyhow::anyhow!("service unavailable"))
            .await
            .unwrap()
    );
    let delayed = anyhow::anyhow!("busy [retry_after_seconds=1]");
    assert!(recover(&mut host, 1, &delayed).await.unwrap());
    assert!(recover(&mut host, 1, &delayed).await.unwrap());
    assert!(!recover(&mut host, 1, &delayed).await.unwrap());
    assert_eq!(host.failures, 3);
}
