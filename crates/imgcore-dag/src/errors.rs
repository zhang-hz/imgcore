use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors that can occur during DAG operations.
#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DagError {
    /// A cycle was detected in the graph, which is not allowed.
    #[error("cycle detected")]
    Cycle,
    /// The specified node was not found in the graph.
    #[error("node {id} not found")]
    NodeNotFound { id: u64 },
    /// An error propagated from an image operation.
    #[error("op error: {0}")]
    #[serde(skip)]
    Op(#[from] imgcore_ops_sdk::OpError),
    /// Two ports are incompatible (e.g. mismatched channel count).
    #[error("incompatible ports: {0}")]
    IncompatiblePorts(String),
    /// No input data available for a node.
    #[error("no input")]
    NoInput,
    /// An I/O error occurred.
    #[error("io: {0}")]
    Io(String),
    /// An internal error (e.g. lock poisoning, capacity overflow).
    #[error("internal: {0}")]
    Internal(String),
    /// Evaluation was cancelled — either by an explicit user request or by
    /// the watchdog tripping its time budget.
    #[error("evaluation cancelled")]
    Cancelled,
}

/// Convenience alias for `Result<T, DagError>`.
pub type DagResult<T> = Result<T, DagError>;
