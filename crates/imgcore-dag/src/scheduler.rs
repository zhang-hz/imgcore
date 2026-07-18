use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::errors::DagResult;
use crate::graph::Graph;

pub struct Scheduler {
    graph: Arc<Mutex<Graph>>,
    cancel: CancelToken,
}

impl Scheduler {
    pub fn new(graph: Arc<Mutex<Graph>>) -> Self {
        Self {
            graph,
            cancel: CancelToken::new(),
        }
    }

    pub fn evaluate(&self) -> DagResult<()> {
        let mut g = self.graph.lock().unwrap();
        super::executor::evaluate_graph(&mut g)?;
        Ok(())
    }

    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    pub fn reset_cancel(&self) {
        self.cancel.reset();
    }
}

pub struct Debouncer {
    debounce_ms: u64,
    last: Mutex<std::time::Instant>,
}

impl Debouncer {
    pub fn new(debounce_ms: u64) -> Self {
        Self {
            debounce_ms,
            last: Mutex::new(std::time::Instant::now()),
        }
    }

    pub fn poke(&self) -> bool {
        let mut t = self.last.lock().unwrap();
        if t.elapsed() >= std::time::Duration::from_millis(self.debounce_ms) {
            *t = std::time::Instant::now();
            true
        } else {
            false
        }
    }

    pub fn ready(&self) -> bool {
        self.last
            .lock()
            .unwrap()
            .elapsed()
            >= std::time::Duration::from_millis(self.debounce_ms)
    }
}

#[derive(Clone)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }

    pub fn reset(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}
