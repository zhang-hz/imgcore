use serde::{Deserialize, Serialize};

use crate::graph::NodeId;

/// Events emitted during DAG execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DagEvent {
    /// A node was evaluated successfully. Payload is `(NodeId, duration_us)`.
    NodeEvaluated(NodeId, u64),
    /// A node evaluation failed. Payload is `(NodeId, error_message)`.
    EvaluationFailed(NodeId, String),
    /// The full graph evaluation has completed.
    EvaluationComplete,
    /// An ongoing evaluation acknowledged a cancellation request.
    CancelAck,
}

/// A simple in-process event bus backed by an mpsc channel.
///
/// Use `publish` to send events and `try_recv` to poll for them.
#[derive(Serialize)]
pub struct EventBus {
    #[serde(skip)]
    rx: std::sync::mpsc::Receiver<DagEvent>,
    #[serde(skip)]
    tx: std::sync::mpsc::Sender<DagEvent>,
}

impl EventBus {
    /// Create a new `EventBus`.
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self { tx, rx }
    }

    /// Publish an event to all subscribers.
    pub fn publish(&self, e: DagEvent) {
        let _ = self.tx.send(e);
    }

    /// Attempt to receive an event without blocking.
    pub fn try_recv(
        &self,
    ) -> Result<DagEvent, std::sync::mpsc::TryRecvError> {
        self.rx.try_recv()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
