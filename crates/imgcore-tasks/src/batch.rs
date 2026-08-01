//! Batch scheduling with rayon per-file parallel execution and error isolation.

use crate::pause::PauseToken;
use crate::progress::{BatchProgress, ProgressChannel};
use crate::{BatchError, BatchTask, CancelToken, TaskResult};
use imgcore_io::CodecRegistry;
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_state::Preset;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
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
    /// 共享 OpRegistry（BatchScheduler::new 内 register_all 构建一次）。
    pub op_registry: Arc<OpRegistry>,
    pub cancel: CancelToken,
    pub pause: PauseToken,
    pub progress: ProgressChannel,
    /// 日志回调：(code, fields_json)。tui 层转换 LogEntry 入环。
    /// Mutex 包装以便 `&self` 设置（scheduler 常驻 Arc<AppStateHandle>）。
    pub on_log: Mutex<Option<Arc<LogCallback>>>,
    written: Arc<Mutex<Vec<PathBuf>>>, // 已写输出路径（取消清理用）
}

/// 日志回调签名：(code, fields_json)。
pub type LogCallback = dyn Fn(&str, serde_json::Value) + Send + Sync;

impl Clone for BatchScheduler {
    fn clone(&self) -> Self {
        Self {
            registry: Arc::clone(&self.registry),
            op_registry: Arc::clone(&self.op_registry),
            cancel: self.cancel.clone(),
            pause: self.pause.clone(),
            progress: self.progress.clone(),
            on_log: Mutex::new(
                self.on_log
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone(),
            ),
            written: Arc::clone(&self.written),
        }
    }
}

impl BatchScheduler {
    pub fn new(registry: Arc<CodecRegistry>) -> Self {
        let mut op_registry = OpRegistry::new();
        register_all(&mut op_registry);
        Self {
            registry,
            op_registry: Arc::new(op_registry),
            cancel: CancelToken::new(),
            pause: PauseToken::new(),
            progress: ProgressChannel::new(256),
            on_log: Mutex::new(None),
            written: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn set_on_log(&self, cb: impl Fn(&str, serde_json::Value) + Send + Sync + 'static) {
        *self.on_log.lock().unwrap_or_else(|p| p.into_inner()) = Some(Arc::new(cb));
    }

    fn log(&self, code: &str, fields: serde_json::Value) {
        let guard = self.on_log.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(cb) = guard.as_ref() {
            cb(code, fields);
        }
    }

    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Pause batch processing（文件粒度：当前文件完成后暂停新任务启动）。
    pub fn pause(&self) {
        self.pause.pause();
        tracing::info!(code = "batch_paused", "batch paused");
    }

    /// Resume batch processing。
    pub fn resume(&self) {
        self.pause.resume();
        tracing::info!(code = "batch_resumed", "batch resumed");
    }

    /// 已写输出路径快照（取消清理测试用）。
    pub fn written_paths(&self) -> Vec<PathBuf> {
        self.written
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    /// 清理已写文件（取消时调用；返回删除成功的路径）。
    pub fn cleanup_written(&self) -> Vec<PathBuf> {
        let paths = self.written_paths();
        for p in &paths {
            let _ = std::fs::remove_file(p);
        }
        self.written
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clear();
        paths
    }

    /// Run batch: per-file parallel via rayon, per-layer parallel inside DAG.
    /// 每个文件失败隔离；返回失败文件集 `(file_id, error)`（全成功为空 Vec）；
    /// 取消时清理已写文件并返回 `Err(BatchError::Cancelled)`。
    ///
    /// 取消语义为**文件粒度**：取消时正在执行的文件继续跑完（不中途打断），
    /// 尚未启动的文件不再启动；已写产物由 `cleanup_written` 清理。
    /// 共享 `CancelToken` 为一次性——run 取消返回前会 `reset()`，
    /// 保证后续批次不受影响（否则 token 保持已取消，所有后续批次立即失败）。
    pub async fn run(
        &self,
        batch_id: Uuid,
        preset: Arc<Preset>,
        file_paths: Vec<(Uuid, PathBuf, PathBuf)>, // (file_id, src, dst)
    ) -> Result<Vec<(Uuid, String)>, BatchError> {
        let registry = Arc::clone(&self.registry);
        let op_registry = Arc::clone(&self.op_registry);
        let cancel = self.cancel.clone();
        let pause = self.pause.clone();
        let total = file_paths.len();
        let started = std::time::Instant::now();
        let handle = Handle::current();
        let written = Arc::clone(&self.written);
        // 每批只跟踪本批已写文件：避免上一批的输出在本批取消时被误删。
        written.lock().unwrap_or_else(|p| p.into_inner()).clear();
        // 逐文件实时进度（spec §8.2）：broadcast sender 克隆进 par_iter 闭包。
        let progress = self.progress.clone();

        tracing::info!(
            code = "batch_started",
            batch_id = %batch_id,
            file_count = total,
            preset_id = %preset.id,
            "batch started"
        );
        self.log(
            "batch_started",
            serde_json::json!({
                "batch_id": batch_id, "file_count": total, "preset_id": preset.id }),
        );

        // 进度计数 (done, success, failed)：锁内推进并发送，保证 done 序列
        // 与发送顺序一致（单调不减）。
        let counters = Arc::new(Mutex::new((0usize, 0usize, 0usize)));

        let cancel_inner = cancel.clone();
        let results: Vec<TaskResult> = tokio::task::spawn_blocking(move || {
            file_paths
                .par_iter()
                .map(|(file_id, src, dst)| {
                    // 暂停：文件粒度（paused 时轮询等待，不启动新文件）
                    while pause.is_paused() && !cancel_inner.is_cancelled() {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    if cancel_inner.is_cancelled() {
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
                        op_registry: Arc::clone(&op_registry),
                    };
                    let result = handle.block_on(task.run(&preset));
                    if result.error.is_none() {
                        if let Ok(mut w) = written.lock() {
                            w.push(dst.clone());
                        }
                    }
                    // 逐文件实时进度（spec §8.2）
                    if let Ok(mut c) = counters.lock() {
                        c.0 += 1;
                        if result.error.is_none() {
                            c.1 += 1;
                        } else {
                            c.2 += 1;
                        }
                        progress.send(BatchProgress {
                            batch_id,
                            done: c.0,
                            total,
                            current_file: Some(*file_id),
                            success: c.1,
                            failed: c.2,
                        });
                    }
                    result
                })
                .collect()
        })
        .await
        .map_err(|e| BatchError::Internal(e.to_string()))?;

        let mut success = 0u32;
        let mut failed_files = Vec::new();
        for r in &results {
            match &r.error {
                Some(e) => {
                    failed_files.push((r.file_id, e.to_string()));
                }
                None => success += 1,
            }
        }

        if cancel.is_cancelled() {
            let cleaned = self.cleanup_written();
            let cleaned_list: Vec<String> =
                cleaned.iter().map(|p| p.display().to_string()).collect();
            tracing::warn!(
                code = "batch_cancelled",
                batch_id = %batch_id,
                done = results.len(),
                total = total,
                cleaned_files = ?cleaned_list,
                "batch cancelled, cleaned partial outputs"
            );
            self.log(
                "batch_cancelled",
                serde_json::json!({
                    "batch_id": batch_id, "done": results.len(), "total": total,
                    "cleaned_files": cleaned_list,
                }),
            );
            // 共享 CancelToken 为一次性：复位，否则本批次取消后所有后续批次
            // 都会立即以 Cancelled 失败（直到应用重启）。
            self.cancel.reset();
            return Err(BatchError::Cancelled);
        }

        tracing::info!(
            code = "batch_completed",
            batch_id = %batch_id,
            success = success,
            failed = failed_files.len(),
            duration_ms = started.elapsed().as_millis() as u64,
            "batch completed"
        );
        self.log(
            "batch_completed",
            serde_json::json!({
                "batch_id": batch_id, "success": success, "failed": failed_files.len(),
                "duration_ms": started.elapsed().as_millis() as u64,
            }),
        );

        Ok(failed_files)
    }
}
