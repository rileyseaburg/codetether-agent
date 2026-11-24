//! A still-existing process group must never be reported as stopped.
#[tokio::test]
async fn observation_keeps_waiting_while_group_exists() {
    // SAFETY: getpgrp reads this test process's group; no signal is sent here.
    let group = unsafe { libc::getpgrp() };
    let result = tokio::time::timeout(
        std::time::Duration::from_millis(30),
        super::shutdown::wait_stopped(group),
    )
    .await;
    assert!(
        result.is_err(),
        "live group was incorrectly reported stopped"
    );
}
