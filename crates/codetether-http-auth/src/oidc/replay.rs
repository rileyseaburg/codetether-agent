//! Bounded replay protection for DPoP proof `jti` values.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_REPLAY_ENTRIES: usize = 50_000;

/// Atomic, bounded replay cache keyed by `(jkt, jti)`.
#[derive(Debug, Clone)]
pub struct ReplayCache {
    ttl: Duration,
    entries: Arc<Mutex<HashMap<String, Instant>>>,
}

impl ReplayCache {
    /// Create a replay cache whose entries expire after `ttl`.
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Record `(jkt, jti)` atomically. Returns `false` if already seen (replay)
    /// or if the cache lock is poisoned (fail closed).
    pub fn check_and_record(&self, jkt: &str, jti: &str) -> bool {
        let now = Instant::now();
        let Ok(mut map) = self.entries.lock() else {
            return false;
        };
        if map.len() >= MAX_REPLAY_ENTRIES {
            map.retain(|_, expires_at| *expires_at > now);
            if map.len() >= MAX_REPLAY_ENTRIES {
                return false;
            }
        }
        let key = format!("{jkt}:{jti}");
        if let Some(expires_at) = map.get(&key)
            && *expires_at > now
        {
            return false;
        }
        map.insert(key, now + self.ttl);
        true
    }
}
