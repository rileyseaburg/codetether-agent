//! Low-cost host and cgroup headroom signals. Missing telemetry is not a failure.
use std::fs;

fn headroom(available: Option<u64>, limit: Option<u64>, used: Option<u64>) -> Option<u64> {
    let group = limit
        .zip(used)
        .map(|(max, current)| max.saturating_sub(current));
    available.into_iter().chain(group).min()
}

pub(super) fn available() -> Option<u64> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let host = fs::read_to_string("/proc/meminfo").ok().and_then(|text| {
        let line = text
            .lines()
            .find(|line| line.starts_with("MemAvailable:"))?;
        line.split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()?
            .checked_mul(1024)
    });
    let read = |name| fs::read_to_string(name).ok()?.trim().parse::<u64>().ok();
    headroom(
        host,
        read("/sys/fs/cgroup/memory.max"),
        read("/sys/fs/cgroup/memory.current"),
    )
}

#[test]
fn smaller_finite_limit_wins() {
    assert_eq!(headroom(Some(900), Some(500), Some(300)), Some(200));
    assert_eq!(headroom(Some(900), None, Some(300)), Some(900));
    assert_eq!(headroom(None, Some(200), Some(300)), Some(0));
    assert_eq!(headroom(None, None, None), None);
}
