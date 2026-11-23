//! Terminal release cannot overtake an accepted output request.
mod drain_support;
use codetether_a2a_http::worker::output_callback;
use codetether_a2a_worker_core::task_timeline::TaskTimeline;
use std::time::Duration;
#[tokio::test]
async fn release_waits_for_output_receipt_and_rejects_failed_delivery() {
    for reject in [false, true] {
        let mut timeline = TaskTimeline::new("task", 60);
        timeline.set_run_id(Some("run".into()));
        let (target, mut events, gate, server) =
            drain_support::server(timeline.output_delivery(), reject).await;
        let callback = output_callback::build_output_callback(
            target.clone(),
            codetether_bus_core::AgentBus::new().into_arc(),
        );
        callback("last output".into());
        assert_eq!(events.recv().await, Some("output"));
        let release = tokio::spawn(drain_support::release::send(target, timeline));
        if !reject {
            assert!(
                tokio::time::timeout(Duration::from_millis(20), events.recv())
                    .await
                    .is_err()
            );
            assert!(!release.is_finished());
            gate.notify_one();
            assert_eq!(
                tokio::time::timeout(Duration::from_secs(2), events.recv())
                    .await
                    .unwrap(),
                Some("release")
            );
        }
        let result = tokio::time::timeout(Duration::from_secs(2), release)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(result.is_err(), reject);
        if reject {
            assert!(events.try_recv().is_err());
        }
        callback("late output".into());
        assert!(events.try_recv().is_err());
        server.abort();
    }
}
