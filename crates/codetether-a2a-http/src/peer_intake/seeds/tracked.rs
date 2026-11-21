//! Miss counting for configured seed peers.
//!
//! mDNS peers age out through liveness tracking; seeds are polled instead, so
//! consecutive failed polls are what marks a seed peer as gone.
use std::collections::HashMap;

/// Consecutive failed polls after which a seed peer is dropped.
pub(super) const MAX_MISSES: u8 = 3;

struct Seen {
    name: String,
    endpoint: String,
    misses: u8,
}

/// Last successful sighting per configured seed.
#[derive(Default)]
pub(super) struct Tracked(HashMap<String, Seen>);

impl Tracked {
    /// Record a successful probe. Returns the previous card name when the
    /// seed now answers under a different one (peer restarted).
    pub(super) fn seen(&mut self, seed: &str, name: &str, endpoint: &str) -> Option<String> {
        let seen = Seen {
            name: name.to_string(),
            endpoint: endpoint.to_string(),
            misses: 0,
        };
        let old = self.0.insert(seed.to_string(), seen)?;
        (old.name != name).then_some(old.name)
    }

    /// Record a failed probe. Returns `(card name, endpoint)` once the seed
    /// has missed [`MAX_MISSES`] polls in a row.
    pub(super) fn missed(&mut self, seed: &str) -> Option<(String, String)> {
        let seen = self.0.get_mut(seed)?;
        seen.misses += 1;
        if seen.misses < MAX_MISSES {
            return None;
        }
        self.0.remove(seed).map(|seen| (seen.name, seen.endpoint))
    }
}

#[cfg(test)]
#[path = "tracked_tests.rs"]
mod tests;
