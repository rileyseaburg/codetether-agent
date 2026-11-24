//! Shutdown success requires reaping; invalid ownership must not send a signal.
use super::{Guard, configure};
use std::time::Duration;
fn command(configured: bool) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new("sleep");
    cmd.arg("60").kill_on_drop(true);
    if configured {
        configure(&mut cmd);
    }
    cmd
}
#[tokio::test]
async fn confirms_child_exit_and_disarms_after_group_disappears() {
    let mut child = command(true).spawn().unwrap();
    let mut guard = Guard::attach(&child);
    guard
        .terminate_and_wait(&mut child, Duration::from_secs(5))
        .await
        .unwrap();
    assert!(!guard.armed && child.try_wait().unwrap().is_some());
}
#[tokio::test]
async fn rejects_mismatched_child_without_stopping_it() {
    let mut owned = command(true).spawn().unwrap();
    let mut other = command(true).spawn().unwrap();
    let mut guard = Guard::attach(&owned);
    let error = guard
        .terminate_and_wait(&mut other, Duration::from_secs(1))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(other.try_wait().unwrap().is_none());
    other.kill().await.unwrap();
    guard
        .terminate_and_wait(&mut owned, Duration::from_secs(5))
        .await
        .unwrap();
}
#[tokio::test]
async fn rejects_child_outside_its_own_group() {
    let mut child = command(false).spawn().unwrap();
    let mut guard = Guard::attach(&child);
    let error = guard
        .terminate_and_wait(&mut child, Duration::from_secs(1))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(child.try_wait().unwrap().is_none());
    guard.disarm();
    child.kill().await.unwrap();
}
