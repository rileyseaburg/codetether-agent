#![cfg(unix)]
use codetether_command_session::{CommandTurn, Registry, spawn_direct};
use std::{sync::Arc, time::Duration};
#[tokio::test]
async fn cancelled_turn_kills_children_but_normal_turn_keeps_handles() {
    let commands = Arc::new(Registry::default());
    let dir = tempfile::tempdir().unwrap();
    let child = spawn_direct(
        "sh",
        &["-c".into(), "sleep 0.4; printf leaked > marker".into()],
        dir.path(),
        false,
        &[],
    )
    .await
    .unwrap();
    let id = commands.insert(child).await.unwrap();
    CommandTurn::new(commands.clone()).disarm();
    assert_eq!(commands.pending(), vec![id]);
    let guard = CommandTurn::new(commands.clone());
    let turn = tokio::spawn(async move {
        let _guard = guard;
        std::future::pending::<()>().await;
    });
    turn.abort();
    assert!(turn.await.unwrap_err().is_cancelled());
    assert!(commands.pending().is_empty());
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert!(!dir.path().join("marker").exists());
}
