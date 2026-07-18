use std::sync::{Arc, Mutex};

use crate::cancel::CancelToken;
use crate::errors::{DagError, DagResult};
use crate::graph::Graph;

/// A thread-safe graph scheduler.
///
/// `Scheduler` wraps a `Graph` behind an `Arc<Mutex>` and provides a
/// `CancelToken` for cooperatively cancelling an in-progress evaluation.
pub struct Scheduler {
    graph: Arc<Mutex<Graph>>,
    cancel: CancelToken,
}

impl Scheduler {
    /// Create a new `Scheduler` that operates on the given shared graph.
    pub fn new(graph: Arc<Mutex<Graph>>) -> Self {
        Self {
            graph,
            cancel: CancelToken::new(),
        }
    }

    /// Evaluate the graph in topological order.
    ///
    /// Acquires the graph lock; returns `DagError::Internal` if the lock is
    /// poisoned.
    pub fn evaluate(&self) -> DagResult<()> {
        let mut g = self
            .graph
            .lock()
            .map_err(|e| DagError::Internal(format!("lock: {e}")))?;
        super::executor::evaluate_graph(&mut g)?;
        Ok(())
    }

    /// Request cancellation of the current evaluation.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Reset the cancellation flag so future evaluations can proceed.
    pub fn reset_cancel(&self) {
        self.cancel.reset();
    }
}

/// A debounce utility that limits how frequently an action can fire.
pub struct Debouncer {
    debounce_ms: u64,
    last: Mutex<std::time::Instant>,
}

impl Debouncer {
    /// Create a `Debouncer` with the given minimum interval in milliseconds.
    pub fn new(debounce_ms: u64) -> Self {
        Self {
            debounce_ms,
            last: Mutex::new(std::time::Instant::now()),
        }
    }

    /// Attempt to fire the action. Returns `true` if the debounce interval has
    /// elapsed, and resets the timer.
    pub fn poke(&self) -> bool {
        let Ok(mut t) = self.last.lock() else {
            return false;
        };
        if t.elapsed() >= std::time::Duration::from_millis(self.debounce_ms) {
            *t = std::time::Instant::now();
            true
        } else {
            false
        }
    }

    /// Check whether the debounce interval has elapsed (read-only, does not
    /// reset the timer).
    pub fn ready(&self) -> bool {
        let Ok(t) = self.last.lock() else {
            return false;
        };
        t.elapsed() >= std::time::Duration::from_millis(self.debounce_ms)
    }
}
