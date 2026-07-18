use serde::{Deserialize, Serialize};

use crate::graph::NodeId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DagEvent {
    NodeEvaluated(NodeId, u64),
    EvaluationFailed(NodeId, String),
    EvaluationComplete,
    CancelAck,
}

#[derive(Serialize)]
pub struct EventBus {
    #[serde(skip)]
    rx: std::sync::mpsc::Receiver<DagEvent>,
    #[serde(skip)]
    tx: std::sync::mpsc::Sender<DagEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self { tx, rx }
    }

    pub fn publish(&self, e: DagEvent) {
        let _ = self.tx.send(e);
    }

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
