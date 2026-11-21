use super::{MAX_MISSES, Tracked};

#[test]
fn unknown_seed_never_expires() {
    let mut tracked = Tracked::default();
    assert!(tracked.missed("seed").is_none());
}

#[test]
fn expires_after_consecutive_misses() {
    let mut tracked = Tracked::default();
    tracked.seen("seed", "peer-1", "http://seed:1");
    for _ in 1..MAX_MISSES {
        assert!(tracked.missed("seed").is_none());
    }
    let expired = tracked.missed("seed");
    assert_eq!(expired, Some(("peer-1".into(), "http://seed:1".into())));
    assert!(tracked.missed("seed").is_none());
}

#[test]
fn success_resets_the_miss_count() {
    let mut tracked = Tracked::default();
    tracked.seen("seed", "peer-1", "http://seed:1");
    tracked.missed("seed");
    tracked.missed("seed");
    assert!(tracked.seen("seed", "peer-1", "http://seed:1").is_none());
    assert!(tracked.missed("seed").is_none());
}

#[test]
fn restart_under_a_new_name_reports_the_old_one() {
    let mut tracked = Tracked::default();
    tracked.seen("seed", "peer-1", "http://seed:1");
    let old = tracked.seen("seed", "peer-2", "http://seed:1");
    assert_eq!(old.as_deref(), Some("peer-1"));
}
