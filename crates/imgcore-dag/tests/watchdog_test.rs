//! P1-6 tests: verify the evaluation watchdog fires its cancel token
//! within the configured budget, and that `Scheduler::evaluate()` returns
//! `DagError::Cancelled` promptly when it does.

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::{DagError, Graph, Scheduler};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde_json::Value;

/// Test op that polls the cancel token while sleeping, so the watchdog
/// can actually abort it mid-process.
#[derive(Clone)]
struct CancelAwareSlowOp {
    id: String,
    sleep: Duration,
    /// Sleep chunk — how often the op polls the cancel token.
    chunk: Duration,
    /// How many chunks we actually slept through (for assertions).
    slept_chunks: Arc<AtomicUsize>,
}

impl CancelAwareSlowOp {
    fn new(id: impl Into<String>, sleep: Duration) -> Self {
        Self {
            id: id.into(),
            sleep,
            chunk: Duration::from_millis(10),
            slept_chunks: Arc::new(AtomicUsize::new(0)),
        }
    }
}

fn static_schema() -> &'static Value {
    Box::leak(Box::new(
        serde_json::json!({"type":"object","properties":{}}),
    ))
}
fn static_params() -> &'static Value {
    Box::leak(Box::new(serde_json::json!({})))
}

impl ImageOp for CancelAwareSlowOp {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        static_schema()
    }
    fn params(&self) -> &Value {
        static_params()
    }
    fn set_params(&mut self, _: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = Instant::now();
        while start.elapsed() < self.sleep {
            if ctx.cancel.is_cancelled() {
                // Cooperatively abort. We still need to return something,
                // so echo back the first input if any, else a 1x1 placeholder.
                if let Some(first) = inputs.first() {
                    return Ok(vec![Arc::clone(first)]);
                }
                let img = ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb)
                    .map_err(|e| OpError::InternalError(e.to_string()))?;
                return Ok(vec![Arc::new(img)]);
            }
            thread::sleep(self.chunk);
            self.slept_chunks.fetch_add(1, Ordering::SeqCst);
        }
        if let Some(first) = inputs.first() {
            Ok(vec![Arc::clone(first)])
        } else {
            let img = ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb)
                .map_err(|e| OpError::InternalError(e.to_string()))?;
            Ok(vec![Arc::new(img)])
        }
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}

/// `MemoryInput`-style no-op output for tests that just need a pipeline.
fn dummy_input() -> SharedImage {
    Arc::new(ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb).unwrap())
}

#[test]
fn p1_6_watchdog_cancels_long_eval() {
    // Watchdog budget 80ms; the slow op would otherwise sleep 400ms.
    let watchdog = Duration::from_millis(80);
    let sleep = Duration::from_millis(400);

    let slow = CancelAwareSlowOp::new("slow", sleep);
    let slept = Arc::clone(&slow.slept_chunks);

    let mut g = Graph::new();
    let _in_id = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));
    g.add_node(Box::new(slow));

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g)).with_watchdog(watchdog);

    let start = Instant::now();
    let result = sched.evaluate();
    let elapsed = start.elapsed();

    // The watchdog should have tripped well before the op's full sleep.
    // Allow generous slack for CI jitter.
    assert!(
        elapsed < Duration::from_millis(300),
        "watchdog didn't fire in time: {:?} (budget {watchdog:?}, op sleep {sleep:?})",
        elapsed
    );

    // It must report Cancelled.
    match result {
        Err(DagError::Cancelled) => {}
        other => panic!("expected Err(Cancelled), got {other:?}"),
    }

    // The slow op must not have slept through its full budget — the
    // cooperative abort means it bailed out early.
    let chunks = slept.load(Ordering::SeqCst);
    let full_chunks = sleep.as_millis() / 10;
    assert!(
        chunks < (full_chunks as usize),
        "slow op slept {chunks} chunks (expected < {full_chunks}); cancel was not observed"
    );
}

#[test]
fn p1_6_watchdog_does_not_fire_for_fast_eval() {
    let mut g = Graph::new();
    g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));

    let g = Arc::new(RwLock::new(g));
    // Generous budget — this graph finishes in microseconds.
    let sched = Scheduler::new(Arc::clone(&g)).with_watchdog(Duration::from_secs(5));

    let start = Instant::now();
    sched.evaluate().expect("fast eval should succeed");
    let elapsed = start.elapsed();

    assert!(
        elapsed < Duration::from_millis(50),
        "fast eval took {elapsed:?}, expected near-instant"
    );
}

#[test]
fn p1_6_no_watchdog_means_no_cancel() {
    // A slow op but no watchdog configured: the scheduler must not
    // introduce any extra cancellation.
    let sleep = Duration::from_millis(60);
    let mut g = Graph::new();
    g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));
    g.add_node(Box::new(CancelAwareSlowOp::new("slow", sleep)));

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g)); // no watchdog

    let start = Instant::now();
    sched
        .evaluate()
        .expect("eval without watchdog should succeed");
    let elapsed = start.elapsed();

    // The op slept at least its budget (no cancel to interrupt it).
    assert!(
        elapsed >= sleep / 2,
        "op finished too fast ({elapsed:?}) — expected ~{sleep:?}"
    );
}

#[test]
fn p1_6_explicit_cancel_returns_cancelled() {
    // No watchdog — instead, a separate thread cancels the scheduler
    // mid-evaluation. The first iteration's cancel check should trip and
    // `evaluate()` should return `DagError::Cancelled` promptly.
    let mut g = Graph::new();
    let _ = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));
    // Add a slow node so there's time for another thread to flip cancel.
    g.add_node(Box::new(CancelAwareSlowOp::new(
        "slow",
        Duration::from_millis(150),
    )));

    let g = Arc::new(RwLock::new(g));
    let sched = Arc::new(Scheduler::new(Arc::clone(&g)));

    let sched_cancel = Arc::clone(&sched);
    let cancel_handle = thread::spawn(move || {
        // Wait long enough for eval() to be inside the loop, then cancel.
        thread::sleep(Duration::from_millis(30));
        sched_cancel.cancel();
    });

    let start = Instant::now();
    let result = sched.evaluate();
    let elapsed = start.elapsed();

    cancel_handle.join().unwrap();

    match result {
        Err(DagError::Cancelled) => {}
        other => panic!("expected Err(Cancelled), got {other:?}"),
    }
    assert!(
        elapsed < Duration::from_millis(300),
        "evaluate took {elapsed:?}, expected prompt cancel"
    );
}

#[test]
fn p1_6_cancel_before_eval_is_reset() {
    // A cancel() that arrives BEFORE evaluate() must be wiped by the
    // scheduler's reset at the top of evaluate() — otherwise a stale
    // cancel would poison every subsequent run.
    let mut g = Graph::new();
    g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));
    sched.cancel();
    assert!(sched.cancel_token().is_cancelled());
    sched
        .evaluate()
        .expect("eval should succeed after stale cancel");
}

#[test]
fn p1_6_watchdog_cancel_does_not_persist_across_evals() {
    // After a watchdog fires, a subsequent eval with a new (larger)
    // budget should run normally.
    let sleep = Duration::from_millis(150);
    let mut g = Graph::new();
    let _ = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "src",
        dummy_input(),
    )));
    let slow_id = g.add_node(Box::new(CancelAwareSlowOp::new("slow", sleep)));

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));

    // First eval with a tight watchdog — should be cancelled.
    let sched_tight = Scheduler::new(Arc::clone(&g)).with_watchdog(Duration::from_millis(30));
    match sched_tight.evaluate() {
        Err(DagError::Cancelled) => {}
        other => panic!("first eval should be cancelled, got {other:?}"),
    }

    // Mark the slow node dirty so it re-runs, then evaluate without a watchdog.
    sched
        .set_param(slow_id, serde_json::json!({"x": 1}))
        .expect("set_param");
    sched.evaluate().expect("second eval should succeed");
}

#[test]
fn p1_6_watchdog_module_unit_fires_and_stops() {
    // Direct exercise of the Watchdog struct without going through the
    // scheduler. Asserts the budget is respected and stop() prevents cancel.
    use imgcore_dag::{CancelToken, Watchdog};

    // Fires after budget.
    let cancel = CancelToken::new();
    let mut wd = Watchdog::new(cancel.clone(), Duration::from_millis(120));
    wd.start();
    assert!(wd.is_running());
    thread::sleep(Duration::from_millis(250));
    assert!(cancel.is_cancelled(), "watchdog should have fired");
    wd.stop();
    assert!(!wd.is_running());

    // Stop prevents firing.
    let cancel2 = CancelToken::new();
    let mut wd2 = Watchdog::new(cancel2.clone(), Duration::from_millis(150));
    wd2.start();
    thread::sleep(Duration::from_millis(40));
    wd2.stop();
    thread::sleep(Duration::from_millis(200));
    assert!(!cancel2.is_cancelled(), "stop() should suppress cancel");
}
