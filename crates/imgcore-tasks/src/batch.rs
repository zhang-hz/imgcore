//! Batch scheduling types.
//!
//! TODO: Full implementation in future sprints.

use crate::CancelToken;
use uuid::Uuid;

/// Describes the state of a batch job.
pub enum BatchState {
    Pending,
    Running,
    Completed,
    Cancelled,
    Failed(String),
}

/// Schedules and manages execution of multiple [`BatchTask`](crate::BatchTask) instances.
pub struct BatchScheduler {
    batch_id: Uuid,
    cancel_token: CancelToken,
}

impl BatchScheduler {
    /// Create a new scheduler for the given batch.
    pub fn new(batch_id: Uuid) -> Self {
        Self {
            batch_id,
            cancel_token: CancelToken::new(),
        }
    }

    /// The [`CancelToken`] that will stop this batch.
    pub fn cancel_token(&self) -> &CancelToken {
        &self.cancel_token
    }
}
