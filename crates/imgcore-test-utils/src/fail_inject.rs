use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// A test helper that fails (returns `true` from `maybe_fail`) after a given
/// number of calls.
///
/// Useful for simulating flaky operations or resource-exhaustion scenarios.
#[derive(Clone)]
pub struct FailInject {
    counter: Arc<AtomicUsize>,
    threshold: usize,
}

impl FailInject {
    /// Create a `FailInject` that starts returning `true` after `threshold`
    /// calls to `maybe_fail()`.
    pub fn new(threshold: usize) -> Self {
        Self {
            counter: Arc::new(AtomicUsize::new(0)),
            threshold,
        }
    }
    /// Call this in the code being tested. Returns `true` when the call count
    /// has reached or exceeded the threshold.
    pub fn maybe_fail(&self) -> bool {
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        n >= self.threshold
    }
    /// Reset the call counter to zero.
    pub fn reset(&self) {
        self.counter.store(0, Ordering::Relaxed);
    }
}
