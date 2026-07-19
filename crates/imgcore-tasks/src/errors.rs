#![allow(unused_imports, unused_variables, dead_code)]
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BatchError {
    #[error("preset not found: {0}")]
    PresetNotFound(uuid::Uuid),
    #[error("invalid file ids: {0}")]
    InvalidFileIds(String),
    #[error("batch already running: {0}")]
    AlreadyRunning(uuid::Uuid),
    #[error("DAG execution failed: {0}")]
    DAG(#[from] imgcore_dag::DagError),
    #[error("I/O error: {0}")]
    Io(#[from] imgcore_io::IoError),
    #[error("batch cancelled")]
    Cancelled,
    #[error("internal: {0}")]
    Internal(String),
}

pub type BatchResult<T> = Result<T, BatchError>;
