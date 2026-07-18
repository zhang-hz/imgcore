use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct FailInject {
    counter: Arc<AtomicUsize>,
    threshold: usize,
}

impl FailInject {
    pub fn new(threshold: usize) -> Self {
        Self { counter: Arc::new(AtomicUsize::new(0)), threshold }
    }
    pub fn maybe_fail(&self) -> bool {
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        n >= self.threshold
    }
    pub fn reset(&self) { self.counter.store(0, Ordering::Relaxed); }
}
