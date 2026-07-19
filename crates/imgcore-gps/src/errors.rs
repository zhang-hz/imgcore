use thiserror::Error;

#[derive(Debug, Error)]
pub enum GpsError {
    #[error("invalid GPS coordinate: {0}")]
    InvalidCoord(String),
    #[error("invalid DMS value: {reason} (value={value})")]
    InvalidDms { reason: String, value: f64 },
    #[error("API authentication failed")]
    Auth,
    #[error("network request failed: {0}")]
    Network(String),
    #[error("API rate limit exceeded")]
    RateLimit,
    #[error("missing field: {0}")]
    MissingField(String),
}

pub type GpsResult<T> = std::result::Result<T, GpsError>;
