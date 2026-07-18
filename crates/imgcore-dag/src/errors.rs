use thiserror::Error;

#[derive(Debug, Error)]
pub enum DagError {
    #[error("cycle detected")]
    Cycle,
    #[error("node {id} not found")]
    NodeNotFound { id: u64 },
    #[error("op error: {0}")]
    Op(#[from] imgcore_ops_sdk::OpError),
    #[error("incompatible ports: {0}")]
    IncompatiblePorts(String),
    #[error("no input")]
    NoInput,
    #[error("io: {0}")]
    Io(String),
    #[error("internal: {0}")]
    Internal(String),
}

pub type DagResult<T> = Result<T, DagError>;
