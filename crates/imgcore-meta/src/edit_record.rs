use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Record of a single edit operation applied to an image.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditRecord {
    /// When the edit was applied.
    pub timestamp: DateTime<Utc>,
    /// Unique identifier of the operation (e.g. `"hue_rotate"`).
    pub op_id: String,
    /// Parameter snapshot before the edit.
    pub params_before: Value,
    /// Parameter snapshot after the edit.
    pub params_after: Value,
}

impl EditRecord {
    /// Create a new edit record with the current timestamp.
    pub fn new(op_id: impl Into<String>, before: Value, after: Value) -> Self {
        Self {
            timestamp: Utc::now(),
            op_id: op_id.into(),
            params_before: before,
            params_after: after,
        }
    }
}
