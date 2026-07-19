#![allow(clippy::all)]
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GpsError {
    #[error("invalid GPS coordinate: {value}")]
    InvalidCoord { value: String },
    #[error("invalid DMS value: {reason} (value={value})")]
    InvalidDms { reason: String, value: f64 },
    #[error("API authentication failed")]
    Auth,
    #[error("network request failed: {reason}")]
    Network { reason: String },
    #[error("API rate limit exceeded")]
    RateLimit,
    #[error("missing field: {name}")]
    MissingField { name: String },
}

pub type GpsResult<T> = std::result::Result<T, GpsError>;
