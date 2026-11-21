use super::{DiscoveredPeer, Known};

const FULLNAME: &str = "agent._codetether-a2a._tcp.local.";

fn peer(name: &str) -> DiscoveredPeer {
    DiscoveredPeer {
        urls: vec!["http://192.168.1.10:9000".to_string()],
        instance_name: name.to_string(),
        token: None,
    }
}

#[test]
fn replays_advertised_peers_until_they_are_removed() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(4);
    let mut known = Known::default();
    known.remember(FULLNAME, &peer("agent"));

    assert!(known.resend(&tx));
    assert_eq!(rx.try_recv().unwrap().instance_name, "agent");

    known.forget(FULLNAME);
    assert!(known.resend(&tx));
    assert!(rx.try_recv().is_err());
}

#[test]
fn reports_a_closed_intake() {
    let (tx, rx) = tokio::sync::mpsc::channel(1);
    let mut known = Known::default();
    known.remember(FULLNAME, &peer("agent"));
    drop(rx);

    assert!(!known.resend(&tx));
}
