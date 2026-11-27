use codetether_goal_core::TaskLog;

#[tokio::test]
async fn missing_service_never_falls_back_to_local_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal");
    std::fs::write(&path, "\n").unwrap();
    let log = TaskLog::protected(&path, dir.path().join("missing-socket"));
    assert!(log.is_remote());
    assert!(log.read_all().await.is_err());
    assert!(log.read_all_blocking().is_err());
    assert_eq!(std::fs::read_to_string(path).unwrap(), "\n");
}
