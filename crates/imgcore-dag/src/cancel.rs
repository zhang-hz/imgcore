use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// A thread-safe cancellation token.
///
/// Multiple clones share the same underlying atomic flag. Calling `cancel()`
/// on any clone signals all consumers.
#[derive(Clone, Serialize, Deserialize)]
pub struct CancelToken {
    #[serde(skip)]
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    /// Create a new `CancelToken` in the non-cancelled state.
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns `true` if `cancel()` has been called.
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }

    /// Signal cancellation. All clones of this token will return `true` from
    /// `is_cancelled()`.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }

    /// Reset the cancellation flag back to `false`.
    pub fn reset(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}
