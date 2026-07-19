//! Batch progress tracking.
//!
//! TODO: Full implementation in future sprints.

/// A snapshot of batch progress.
pub struct BatchProgress {
    pub total: usize,
    pub completed: usize,
    pub failed: usize,
}

/// A channel through which progress updates are sent / received.
pub enum ProgressChannel {
    /// Command variant to update progress.
    Update(BatchProgress),
}
