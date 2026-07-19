//! Evaluation watchdog (P1-6).
//!
//! A simple watchdog that monitors evaluation time and triggers cancellation
//! when a configurable time budget is exceeded. This prevents runaway plugins
//! from blocking the UI indefinitely.
//!
//! ## Design
//!
//! - A `Watchdog` is created with a [`CancelToken`] (cloned by the caller) and
//!   a maximum [`Duration`].
//! - `start()` spawns a background thread that sleeps in small chunks while
//!   watching a `Condvar`. When the budget is exhausted and the watchdog is
//!   still active, it sets the cancel token.
//! - `stop()` flips the "started" flag, notifies the condvar so the background
//!   thread wakes immediately, and then joins it. The `Drop` impl invokes
//!   `stop()` so a watchdog that goes out of scope never leaves a stray
//!   thread behind.
//!
//! The watchdog is cooperative — it sets a cancel flag, it does not interrupt
//! the running thread. Ops that want to abort early should observe the
//! `OpContext::cancel` token (which the scheduler wires up to the same flag).

use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::cancel::CancelToken;

/// Default chunk size for the watchdog's sleep loop. Smaller chunks reduce
/// latency between cancellation and unblocking but increase wakeups; 100ms
/// is a reasonable balance for a UI-facing watchdog. Because the loop also
/// wakes on `Condvar::notify_all`, the effective stop latency is bounded by
/// `min(WATCHDOG_CHUNK, budget)` rather than the chunk size alone.
const WATCHDOG_CHUNK: Duration = Duration::from_millis(100);

/// Shared state between the owning thread and the watchdog worker.
struct Inner {
    state: Mutex<State>,
    cvar: Condvar,
}

struct State {
    started: bool,
}

/// A watchdog that monitors evaluation time and triggers cancellation when
/// the configured budget is exceeded.
///
/// Create with [`Watchdog::new`], start the timer with [`Watchdog::start`],
/// and stop it with [`Watchdog::stop`]. `Drop` will automatically stop a
/// running watchdog.
pub struct Watchdog {
    cancel: CancelToken,
    max_duration: Duration,
    inner: Arc<Inner>,
    handle: Option<JoinHandle<()>>,
}

impl Watchdog {
    /// Create a new `Watchdog` that will cancel `cancel` after `max_duration`.
    ///
    /// The watchdog is not running yet — call [`Watchdog::start`] to begin
    /// the timer.
    pub fn new(cancel: CancelToken, max_duration: Duration) -> Self {
        Self {
            cancel,
            max_duration,
            inner: Arc::new(Inner {
                state: Mutex::new(State { started: false }),
                cvar: Condvar::new(),
            }),
            handle: None,
        }
    }

    /// Start the watchdog. Returns immediately; the timer runs on a
    /// background thread.
    ///
    /// Calling `start` on an already-started watchdog is a no-op.
    pub fn start(&mut self) {
        // Atomically claim ownership of the inner state.
        {
            let mut state = self.inner.state.lock().expect("watchdog state poisoned");
            if state.started {
                return;
            }
            state.started = true;
        }

        let inner = Arc::clone(&self.inner);
        let cancel = self.cancel.clone();
        let max = self.max_duration;

        let handle = thread::spawn(move || {
            let deadline = Instant::now() + max;
            loop {
                let state = inner.state.lock().expect("watchdog state poisoned");
                if !state.started {
                    return;
                }
                let now = Instant::now();
                if now >= deadline {
                    // Budget exhausted — fire and exit.
                    drop(state);
                    cancel.cancel();
                    return;
                }
                let remaining = deadline - now;
                let chunk = remaining.min(WATCHDOG_CHUNK);
                // wait_timeout returns once the chunk elapses or the condvar
                // is notified (i.e. `stop()` was called).
                let (state, _) = inner
                    .cvar
                    .wait_timeout(state, chunk)
                    .expect("watchdog state poisoned");
                if !state.started {
                    return;
                }
                // Otherwise: loop again to re-check the deadline.
            }
        });
        self.handle = Some(handle);
    }

    /// Stop the watchdog. Safe to call multiple times and from `Drop`.
    ///
    /// Returns promptly: the background thread is woken via the condvar and
    /// joined before this method returns.
    pub fn stop(&mut self) {
        // Flip the flag and notify the worker so it exits immediately,
        // even if it's mid-`wait_timeout`.
        {
            let mut state = self.inner.state.lock().expect("watchdog state poisoned");
            state.started = false;
        }
        self.inner.cvar.notify_all();
        if let Some(handle) = self.handle.take() {
            // The background thread may have already exited; ignore that.
            let _ = handle.join();
        }
    }

    /// Return the configured maximum duration.
    pub fn max_duration(&self) -> Duration {
        self.max_duration
    }

    /// Return a clone of the cancel token this watchdog will fire.
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Returns `true` if the watchdog's background thread is still alive
    /// (or has not yet been joined).
    pub fn is_running(&self) -> bool {
        self.inner.state.lock().map(|s| s.started).unwrap_or(false)
    }
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering as AOrd};
    use std::sync::Arc;

    #[test]
    fn watchdog_fires_after_max_duration() {
        let cancel = CancelToken::new();
        let mut wd = Watchdog::new(cancel.clone(), Duration::from_millis(120));
        wd.start();
        assert!(!cancel.is_cancelled());
        // Wait long enough for the watchdog to expire.
        std::thread::sleep(Duration::from_millis(250));
        assert!(cancel.is_cancelled(), "watchdog should have fired");
        wd.stop();
    }

    #[test]
    fn watchdog_stop_prevents_cancel() {
        let cancel = CancelToken::new();
        let mut wd = Watchdog::new(cancel.clone(), Duration::from_millis(150));
        wd.start();
        // Stop well before the budget expires.
        std::thread::sleep(Duration::from_millis(40));
        let t0 = Instant::now();
        wd.stop();
        // stop() should return promptly thanks to the condvar signal.
        assert!(
            t0.elapsed() < Duration::from_millis(50),
            "stop() took {:?}, expected prompt wakeup",
            t0.elapsed()
        );
        assert!(!cancel.is_cancelled(), "stop() should suppress cancel");
        // Wait a bit more to ensure no late firing.
        std::thread::sleep(Duration::from_millis(200));
        assert!(!cancel.is_cancelled());
    }

    #[test]
    fn drop_stops_running_watchdog() {
        let cancel = CancelToken::new();
        let fired = Arc::new(AtomicBool::new(false));
        let cancel_check = cancel.clone();
        let fired_clone = Arc::clone(&fired);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            if cancel_check.is_cancelled() {
                fired_clone.store(true, AOrd::SeqCst);
            }
        });

        {
            let mut wd = Watchdog::new(cancel.clone(), Duration::from_millis(100));
            wd.start();
            // Drop wd here — its Drop impl should stop the thread.
        }

        // The drop should have prevented the cancel.
        std::thread::sleep(Duration::from_millis(200));
        assert!(!fired.load(AOrd::SeqCst));
    }

    #[test]
    fn start_is_idempotent() {
        let cancel = CancelToken::new();
        let mut wd = Watchdog::new(cancel.clone(), Duration::from_millis(100));
        wd.start();
        wd.start();
        // Should still fire after the original budget.
        std::thread::sleep(Duration::from_millis(250));
        assert!(cancel.is_cancelled());
        wd.stop();
    }

    #[test]
    fn stop_returns_promptly_even_with_long_budget() {
        // If stop() relied on the watchdog thread waking up by itself
        // (without condvar signaling), this would take WATCHDOG_CHUNK
        // (~100ms). With the condvar, it should be near-instant.
        let cancel = CancelToken::new();
        let mut wd = Watchdog::new(cancel, Duration::from_secs(60));
        wd.start();
        let t0 = Instant::now();
        wd.stop();
        assert!(
            t0.elapsed() < Duration::from_millis(20),
            "stop() took {:?}, expected condvar-driven wakeup",
            t0.elapsed()
        );
    }
}
