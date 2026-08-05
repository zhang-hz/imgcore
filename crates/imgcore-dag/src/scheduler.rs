use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use imgcore_buffer::SharedImage;
use imgcore_ops_sdk::ImageOp;
use serde_json::Value;

use crate::cancel::CancelToken;
use crate::errors::{DagError, DagResult};
use crate::executor::execute_node_with_cancel;
use crate::graph::{Graph, NodeId};
use crate::invalidation::invalidate_downstream;
use crate::topology;
use crate::watchdog::Watchdog;

/// A thread-safe graph scheduler with phased locking (P1-2).
///
/// `Scheduler` wraps a `Graph` behind an `Arc<RwLock<...>>` and provides a
/// `CancelToken` for cooperatively cancelling an in-progress evaluation.
/// A watchdog (P1-6) can be attached via [`Scheduler::with_watchdog`] to
/// automatically trip the cancel token if evaluation exceeds a time budget.
///
/// ## Locking model
///
/// The DAG lock is held only **briefly** during evaluation:
///
/// 1. **Phase 1 (read lock)**: compute the topological order.
/// 2. **Phase 2 (per-node, no lock)**: for each node in topo order:
///    - acquire read lock briefly to snapshot the cloned op + cached inputs,
///    - release the lock and call `op.process()` **without holding the graph lock**,
///    - acquire write lock briefly to commit the cached output.
/// 3. **Concurrent UI calls** (e.g. `set_param`) acquire the write lock between
///    the brief read snapshots above and therefore do not block on the (often
///    tens of milliseconds) `process()` call.
pub struct Scheduler {
    graph: Arc<RwLock<Graph>>,
    cancel: CancelToken,
    /// If `Some`, evaluation will spawn a watchdog that cancels after this
    /// many seconds. If `None`, no watchdog is created.
    watchdog_duration: Option<Duration>,
}

impl Scheduler {
    /// Create a new `Scheduler` that operates on the given shared graph.
    pub fn new(graph: Arc<RwLock<Graph>>) -> Self {
        Self {
            graph,
            cancel: CancelToken::new(),
            watchdog_duration: None,
        }
    }

    /// Builder-style: configure a watchdog that cancels an in-progress
    /// evaluation after `max_duration`. The watchdog is created lazily on
    /// each `evaluate()` call so the budget is fresh for every run.
    pub fn with_watchdog(mut self, max_duration: Duration) -> Self {
        self.watchdog_duration = Some(max_duration);
        self
    }

    /// Evaluate the graph in topological order using phased locking.
    ///
    /// Returns `DagError::Cancelled` if the cancel token was tripped during
    /// evaluation (either by an explicit `cancel()` call or by a configured
    /// watchdog). Returns `DagError::Internal` if the graph lock is poisoned,
    /// or any `OpError` propagated from an underlying operator.
    pub fn evaluate(&self) -> DagResult<()> {
        // Reset the cancel flag so a previous cancel() doesn't poison this run.
        self.cancel.reset();

        // Spin up the watchdog (if configured). It will flip self.cancel after
        // its budget, which both the per-node check below and well-behaved ops
        // observe.
        let mut watchdog = self
            .watchdog_duration
            .map(|d| Watchdog::new(self.cancel.clone(), d));
        if let Some(wd) = watchdog.as_mut() {
            wd.start();
        }

        let result = self.evaluate_inner();

        // Stop the watchdog regardless of outcome — `Drop` would do this too,
        // but stopping explicitly makes the thread-join deterministic.
        if let Some(wd) = watchdog.as_mut() {
            wd.stop();
        }

        result
    }

    /// Inner evaluation loop, split out so `evaluate()` can wrap it with the
    /// watchdog lifecycle.
    fn evaluate_inner(&self) -> DagResult<()> {
        // Phase 1: brief read lock to compute the topo order.
        let topo_order: Vec<NodeId> = {
            let g = self
                .graph
                .read()
                .map_err(|e| DagError::Internal(format!("read lock: {e}")))?;
            topology::topo_order(&g)?
        };

        // Phase 2: process each node with phased locking. Check the cancel
        // token before each node so a tripped watchdog (or user cancel)
        // aborts as soon as the current node finishes.
        for id in topo_order {
            if self.cancel.is_cancelled() {
                return Err(DagError::Cancelled);
            }
            self.process_node(id)?;
        }
        Ok(())
    }

    /// Set parameters on a node. Acquires the write lock only briefly.
    ///
    /// Designed to be called from the UI thread (e.g. when a slider is
    /// dragged): the lock is held only long enough to update the op's
    /// parameters and mark the node dirty — it does **not** block on a
    /// concurrent `evaluate()` that is currently inside `op.process()`.
    ///
    /// 缓存失效沿依赖边传播（audit F20 HIGH）：参数变更后目标节点及其全部
    /// 下游节点置 dirty 并清空缓存——否则 evaluate 时清洁节点跳过（跳过仅
    /// 在 `desc.dirty == false && cached.is_some()` 时发生），下游会继续
    /// 使用陈旧输出。
    ///
    /// Returns `DagError::NodeNotFound` if the node does not exist, and the
    /// underlying `SchemaError` if the parameters are rejected.
    pub fn set_param(&self, id: NodeId, params: Value) -> DagResult<()> {
        let mut g = self
            .graph
            .write()
            .map_err(|e| DagError::Internal(format!("write lock: {e}")))?;
        let desc = g
            .get_node_mut(id)
            .ok_or(DagError::NodeNotFound { id: id.0 })?;
        desc.op
            .set_params(params)
            .map_err(|e| DagError::Internal(format!("schema: {e}")))?;
        desc.dirty = true;
        // 沿依赖边失效全部下游（invalidate_downstream 从 root 出发 DFS）。
        invalidate_downstream(&mut *g, id);
        Ok(())
    }

    /// Process a single node with phased locking.
    ///
    /// Read-lock briefly to clone the op and snapshot cached inputs from
    /// predecessors, release the lock, run `op.process()` with the scheduler's
    /// cancel token wired into the `OpContext`, then write-lock briefly to
    /// commit the result.
    fn process_node(&self, id: NodeId) -> DagResult<()> {
        // Brief read lock: snapshot op (cloned) + cached inputs from predecessors.
        let snapshot: Option<(Box<dyn ImageOp>, Vec<SharedImage>)> = {
            let g = self
                .graph
                .read()
                .map_err(|e| DagError::Internal(format!("read lock: {e}")))?;
            let desc = g.get_node(id).ok_or(DagError::NodeNotFound { id: id.0 })?;

            // Skip clean nodes with a cached output — the dirty propagation
            // semantics from `evaluate_graph` are preserved here.
            if !desc.dirty && desc.cached.is_some() {
                return Ok(());
            }

            // Collect inputs from predecessors' cached outputs (Arc-clone),
            // 按边上的 dst_port 路由（audit F20——多输入节点不得按边序拼接）。
            let mut by_port: Vec<(u8, SharedImage)> = Vec::new();
            for (pred, dst_port) in g.predecessor_ports(id) {
                if let Some(p_desc) = g.get_node(pred) {
                    if let Some(ref cached) = p_desc.cached {
                        for img in cached.iter().cloned() {
                            by_port.push((dst_port, img));
                        }
                    }
                }
            }
            by_port.sort_by_key(|(port, _)| *port);
            let inputs: Vec<SharedImage> =
                by_port.into_iter().map(|(_, img)| img).collect();

            Some((desc.op.clone_box(), inputs))
        };

        let (op, inputs) = snapshot.expect("snapshot taken above");

        // Execute WITHOUT holding the graph lock — UI can call set_param freely.
        // We pass our cancel token so the op can observe watchdog / user cancels.
        let outputs = execute_node_with_cancel(&*op, inputs, self.cancel.clone())?;

        // Brief write lock: commit cached output and clear the dirty flag.
        let mut g = self
            .graph
            .write()
            .map_err(|e| DagError::Internal(format!("write lock: {e}")))?;
        if let Some(desc) = g.get_node_mut(id) {
            desc.cached = Some(outputs);
            desc.dirty = false;
            // last_good_params：按文档语义在 evaluate 成功后写入（audit F20——
            // 此前从未写入，undo/redo 快照无源可依）。
            desc.last_good_params = Some(desc.op.params().clone());
        }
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

    /// Return a clone of the inner cancel token. Useful for code that wants
    /// to observe the same cancellation flag as the scheduler.
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Return a clone of the inner `Arc<RwLock<Graph>>`.
    ///
    /// Useful for tests and for code that needs to snapshot the graph under
    /// a read lock without going through the scheduler.
    pub fn graph_handle(&self) -> Arc<RwLock<Graph>> {
        Arc::clone(&self.graph)
    }

    /// Measure how long the graph write lock was held during a single
    /// `set_param` call.
    ///
    /// Returns the elapsed duration; intended for diagnostic/benchmarking use.
    pub fn time_set_param(&self, id: NodeId, params: Value) -> DagResult<Duration> {
        let start = Instant::now();
        self.set_param(id, params)?;
        Ok(start.elapsed())
    }
}

/// A debounce utility that limits how frequently an action can fire.
pub struct Debouncer {
    debounce_ms: u64,
    last: std::sync::Mutex<std::time::Instant>,
}

impl Debouncer {
    /// Create a `Debouncer` with the given minimum interval in milliseconds.
    pub fn new(debounce_ms: u64) -> Self {
        Self {
            debounce_ms,
            last: std::sync::Mutex::new(std::time::Instant::now()),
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
