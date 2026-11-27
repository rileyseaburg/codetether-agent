use codetether_tool_progress::{MetadataSink, with_metadata};
use codetether_verifier_state::observation::{ObservationStore, ReviewStage};
use std::sync::{Arc, Mutex};

#[test]
fn older_observation_keeps_its_own_route_without_replacing_latest() {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let store = Arc::new(ObservationStore::default());
            let left = Arc::new(Mutex::new(Vec::new()));
            let right = Arc::new(Mutex::new(Vec::new()));
            let a = Arc::clone(&left);
            let b = Arc::clone(&right);
            with_metadata(
                Some(MetadataSink::new(move |v| a.lock().unwrap().push(v))),
                async {
                    let older = store.start();
                    with_metadata(
                        Some(MetadataSink::new(move |v| b.lock().unwrap().push(v))),
                        async {
                            let newer = store.start();
                            older.progress().stage(ReviewStage::Snapshot);
                            newer.progress().stage(ReviewStage::ReviewStarted);
                            assert_eq!(store.latest().unwrap().verification_id, newer.id());
                            assert_eq!(
                                left.lock().unwrap()[0]["verifier_progress"]["verification_id"],
                                older.id()
                            );
                            assert_eq!(
                                right.lock().unwrap()[0]["verifier_progress"]["verification_id"],
                                newer.id()
                            );
                        },
                    )
                    .await;
                },
            )
            .await;
            assert!(
                left.lock()
                    .unwrap()
                    .iter()
                    .all(|v| v["verifier_progress"]["version"] == 1)
            );
        });
}
