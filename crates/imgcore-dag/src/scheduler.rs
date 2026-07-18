use std::sync::{Arc, Mutex};

use crate::cancel::CancelToken;
use crate::errors::{DagError, DagResult};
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
        let mut g = self
            .graph
            .lock()
            .map_err(|e| DagError::Internal(format!("lock: {e}")))?;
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
        let Ok(mut t) = self.last.lock() else { return false };
        if t.elapsed() >= std::time::Duration::from_millis(self.debounce_ms) {
            *t = std::time::Instant::now();
            true
        } else {
            false
        }
    }

    pub fn ready(&self) -> bool {
        let Ok(t) = self.last.lock() else { return false };
        t.elapsed() >= std::time::Duration::from_millis(self.debounce_ms)
    }
}
