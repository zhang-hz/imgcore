//! Batch scheduling with rayon per-file parallel execution and error isolation.

use crate::{BatchError, BatchResult, BatchTask, CancelToken, TaskResult};
use imgcore_io::CodecRegistry;
use imgcore_state::Preset;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Handle;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum BatchState {
    Running { done: usize, total: usize },
    Completed { success: usize, failed: usize },
    Cancelled { done: usize, total: usize },
}

pub struct BatchScheduler {
    pub registry: Arc<CodecRegistry>,
    pub cancel: CancelToken,
    pub paused: AtomicBool,
}

impl BatchScheduler {
    pub fn new(registry: Arc<CodecRegistry>) -> Self {
        Self {
            registry,
            cancel: CancelToken::new(),
            paused: AtomicBool::new(false),
        }
    }

    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Pause batch processing (placeholder — signals check via atomic flag).
    pub fn pause(&self) {
        self.paused.store(true, Ordering::Release);
    }

    /// Resume batch processing.
    pub fn resume(&self) {
        self.paused.store(false, Ordering::Release);
    }

    /// Check if batch is paused.
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Acquire)
    }

    /// Run batch: per-file parallel via rayon, per-layer parallel inside DAG.
    /// Each file's failure is isolated.
    pub async fn run(
        &self,
        batch_id: Uuid,
        preset: Arc<Preset>,
        file_paths: Vec<(Uuid, PathBuf, PathBuf)>, // (file_id, src, dst)
    ) -> BatchResult<()> {
        let registry = Arc::clone(&self.registry);
        let cancel = self.cancel.clone();
        let _total = file_paths.len();
        let handle = Handle::current();

        // Run in blocking thread pool (rayon)
        let results: Vec<TaskResult> = tokio::task::spawn_blocking(move || {
            file_paths
                .par_iter()
                .map(|(file_id, src, dst)| {
                    if cancel.is_cancelled() {
                        return TaskResult::failure(
                            *file_id,
                            BatchError::Cancelled,
                            Duration::ZERO,
                        );
                    }
                    let task = BatchTask {
                        file_id: *file_id,
                        source_path: src.clone(),
                        output_path: dst.clone(),
                        registry: Arc::clone(&registry),
                    };
                    handle.block_on(task.run(&preset))
                })
                .collect()
        })
        .await
        .map_err(|e| BatchError::Internal(e.to_string()))?;

        // Process results
        let mut success = 0u32;
        let mut failed = 0u32;
        for r in results {
            match r.error {
                Some(_) => failed += 1,
                None => success += 1,
            }
        }
        tracing::info!("batch {batch_id}: {success} succeeded, {failed} failed");

        Ok(())
    }
}
