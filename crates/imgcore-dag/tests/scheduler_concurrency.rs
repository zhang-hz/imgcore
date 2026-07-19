//! P1-2 tests: verify that `Scheduler::evaluate()` releases the graph lock
//! during `process()` so concurrent `set_param()` calls return quickly.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::{Graph, Scheduler};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde_json::Value;
use std::any::Any;

/// A test op that sleeps for a fixed duration in `process()` so the test
/// can observe whether the graph lock is held during the (artificially
/// long) processing step.
#[derive(Clone)]
struct SlowOp {
    id: String,
    sleep: Duration,
    /// Set to true while inside `process()`; lets the test wait for the
    /// scheduler to actually reach the sleep before issuing `set_param`.
    in_process: Arc<AtomicBool>,
}

impl SlowOp {
    fn new(id: impl Into<String>, sleep: Duration) -> Self {
        Self {
            id: id.into(),
            sleep,
            in_process: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn empty_object_schema() -> &'static Value {
    Box::leak(Box::new(
        serde_json::json!({"type":"object","properties":{}}),
    ))
}
fn empty_params() -> &'static Value {
    Box::leak(Box::new(serde_json::json!({})))
}

impl ImageOp for SlowOp {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        empty_object_schema()
    }
    fn params(&self) -> &Value {
        empty_params()
    }
    fn set_params(&mut self, _: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn process(&self, _: &mut OpContext, _: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        self.in_process.store(true, Ordering::SeqCst);
        thread::sleep(self.sleep);
        // Build a tiny dummy output (1x1, 4ch) so downstream nodes have an
        // image to consume. We don't actually validate its contents here —
        // we only care that the lock was released while we slept.
        let img = ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb)
            .map_err(|e| OpError::InternalError(e.to_string()))?;
        Ok(vec![Arc::new(img)])
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}

/// Build a 1x1 grey image as input.
fn dummy_input() -> SharedImage {
    Arc::new(ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb).unwrap())
}

#[test]
fn p1_2_set_param_does_not_block_during_evaluate() {
    // 200ms sleep inside the op's process() call.
    let sleep = Duration::from_millis(200);
    let slow = SlowOp::new("slow", sleep);
    let in_process = Arc::clone(&slow.in_process);

    let mut g = Graph::new();
    let _in_id = g.add_node(Box::new(SlowOp::new("src", Duration::from_millis(0))));
    let slow_id = g.add_node(Box::new(slow));

    let g = Arc::new(RwLock::new(g));
    let sched = Arc::new(Scheduler::new(Arc::clone(&g)));

    // Spawn the evaluator.
    let sched_eval = Arc::clone(&sched);
    let eval_handle = thread::spawn(move || sched_eval.evaluate());

    // Wait until the slow op's process() is actually executing.
    let deadline = Instant::now() + Duration::from_secs(2);
    while !in_process.load(Ordering::SeqCst) {
        assert!(
            Instant::now() < deadline,
            "evaluator never reached process()"
        );
        thread::sleep(Duration::from_millis(1));
    }

    // Now measure how long set_param takes. With the lock released during
    // process(), this should complete in well under `sleep`.
    let t0 = Instant::now();
    sched
        .set_param(slow_id, serde_json::json!({"any": 1}))
        .expect("set_param should succeed");
    let elapsed = t0.elapsed();

    assert!(
        elapsed < sleep / 2,
        "set_param took {elapsed:?}, expected < {:?} (lock was held during process)",
        sleep / 2,
    );

    eval_handle.join().unwrap().expect("evaluate");
}

#[test]
fn p1_2_set_param_marks_node_dirty_and_re_evaluates() {
    let mut g = Graph::new();
    let _in_id = g.add_node(Box::new(SlowOp::new("src", Duration::from_millis(0))));
    let slow = SlowOp::new("slow", Duration::from_millis(5));
    let in_process = Arc::clone(&slow.in_process);
    let slow_id = g.add_node(Box::new(slow));

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));

    // First evaluation: marks slow node clean.
    sched.evaluate().expect("first eval");
    in_process.store(false, Ordering::SeqCst);

    // Mutate a parameter — should mark the node dirty.
    sched
        .set_param(slow_id, serde_json::json!({"x": 42}))
        .expect("set_param");

    // Second evaluation: must re-run the slow op.
    sched.evaluate().expect("second eval");
    assert!(
        in_process.load(Ordering::SeqCst),
        "second eval should have re-processed the dirty node"
    );
}

#[test]
fn p1_2_concurrent_set_param_does_not_deadlock() {
    // Drive `set_param` from many threads simultaneously; the only invariant
    // is that the system makes progress without deadlocking and every call
    // either succeeds or returns a clear `NodeNotFound` / lock error.
    let mut g = Graph::new();
    let _in_id = g.add_node(Box::new(SlowOp::new("src", Duration::from_millis(0))));
    let n = 8;
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        ids.push(g.add_node(Box::new(SlowOp::new(
            format!("op{i}"),
            Duration::from_millis(2),
        ))));
    }

    let g = Arc::new(RwLock::new(g));
    let sched = Arc::new(Scheduler::new(Arc::clone(&g)));

    let counter = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();
    for id in ids.iter().copied() {
        let sched = Arc::clone(&sched);
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..50 {
                // Concurrent evaluate + set_param from the same thread.
                sched.evaluate().expect("eval");
                sched
                    .set_param(id, serde_json::json!({"v": 1}))
                    .expect("set_param");
                counter.fetch_add(1, Ordering::SeqCst);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(counter.load(Ordering::SeqCst), (n as u64) * 50);
}

/// `MemoryInput` is used as a basic node so we can also confirm that a
/// normal pipeline still evaluates correctly under the new locking model.
#[test]
fn p1_2_plain_pipeline_still_evaluates() {
    let img = dummy_input();
    let mut g = Graph::new();
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("in", img)));
    let b = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "in2",
        dummy_input(),
    )));
    g.connect(a, 0, b, 0).expect("connect");

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));
    sched.evaluate().expect("evaluate");
}
