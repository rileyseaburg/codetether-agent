use crate::reply::PeerReply;

#[test]
fn remote_turn_is_visible_only_to_its_parent() {
    let name = format!("peer-{}", uuid::Uuid::new_v4());
    let turn = super::begin(&name, Some("parent-a"), "inspect CI");
    let running = super::snapshots(Some("parent-a"));
    assert!(
        running
            .iter()
            .any(|peer| peer.name == name && peer.is_processing)
    );
    assert!(super::snapshots(Some("parent-b")).is_empty());

    turn.settle(&PeerReply::ok("run failed in lint"));
    let done = super::snapshots(Some("parent-a"));
    assert!(
        done.iter()
            .any(|peer| peer.name == name && !peer.is_processing)
    );
    let transcript = super::transcript(&name, "parent-a").unwrap();
    assert_eq!(transcript.len(), 2);
}

#[test]
fn snapshot_reports_whether_the_peer_is_still_discovered() {
    let suffix = uuid::Uuid::new_v4();
    let name = format!("reach-peer-{suffix}");
    let parent = format!("reach-parent-{suffix}");
    super::begin(&name, Some(&parent), "ping").settle(&PeerReply::ok("pong"));
    assert!(!super::snapshots(Some(&parent))[0].reachable);

    let card = serde_json::from_value(serde_json::json!({
        "name": name, "description": "test", "url": "http://127.0.0.1:1",
        "version": "1", "capabilities": {}, "skills": []
    }))
    .unwrap();
    codetether_a2a_discovery::routes::register(&card, "http://127.0.0.1:1", None);
    assert!(super::snapshots(Some(&parent))[0].reachable);
    codetether_a2a_discovery::routes::remove(&name);
    assert!(!super::snapshots(Some(&parent))[0].reachable);
}

#[test]
fn cancelled_remote_turn_does_not_remain_working() {
    let suffix = uuid::Uuid::new_v4();
    let name = format!("cancelled-peer-{suffix}");
    let parent = format!("cancelled-parent-{suffix}");
    let turn = super::begin(&name, Some(&parent), "wait forever");
    drop(turn);

    let peers = super::snapshots(Some(&parent));
    let peer = peers.iter().find(|peer| peer.name == name).unwrap();
    assert!(!peer.is_processing);
    assert!(peer.failed);
    assert_eq!(super::transcript(&name, &parent).unwrap().len(), 2);
}
