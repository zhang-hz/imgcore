use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// A simple counter-based metrics collector.
///
/// Metrics are stored as `AtomicU64` values keyed by name.
#[derive(Serialize, Deserialize)]
pub struct Metrics {
    #[serde(skip)]
    counters: HashMap<String, AtomicU64>,
}

impl Metrics {
    /// Create a new empty `Metrics` collector.
    pub fn new() -> Self {
        Self {
            counters: HashMap::new(),
        }
    }

    /// Increment the counter for the given key by 1.
    pub fn increment(&mut self, key: impl Into<String>) {
        let k = key.into();
        self.counters
            .entry(k)
            .or_insert(AtomicU64::new(0))
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Get the current value of a counter (0 if the key has never been incremented).
    pub fn get(&self, key: &str) -> u64 {
        self.counters
            .get(key)
            .map(|c| c.load(Ordering::Relaxed))
            .unwrap_or(0)
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}
