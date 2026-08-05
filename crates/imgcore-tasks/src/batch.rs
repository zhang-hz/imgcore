//! Batch scheduling with rayon per-file parallel execution and error isolation.

use crate::pause::PauseToken;
use crate::progress::{BatchProgress, BatchProgressState, FileStatus, ProgressChannel};
use crate::{BatchError, BatchTask, CancelToken};
use imgcore_io::CodecRegistry;
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_state::batch::BatchProcessParams;
use imgcore_state::Preset;
use rayon::prelude::*;
use std::collections::HashMap;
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

/// run 的完整结果：正常完成与取消共用（取消通过 `cancelled` 表达，不再把
/// 取消伪装成 Err——历史记录据此按真实逐项状态标注）。
#[derive(Debug, Clone)]
pub struct BatchRunOutcome {
    /// 本批是否被取消（取消语义为文件粒度：在途文件跑完、未启动文件不再启动）。
    pub cancelled: bool,
    /// 成功写出输出的文件（取消时 = 取消前已完成项，输出保留——文档"已完成保留"）。
    pub done: Vec<Uuid>,
    /// 最终失败（重试耗尽）的文件。
    pub failed: Vec<(Uuid, String)>,
}

/// 单次 run 的活动批次控制：取消/暂停令牌与已写列表按批次实例持有，
/// run 返回前随实例释放——并发批次互不干扰，batch_cancel/pause/resume
/// 只影响对应批次（不再有"旧批次残留标志误杀新批次"的共享状态问题）。
struct ActiveBatch {
    batch_id: Uuid,
    cancel: CancelToken,
    pause: PauseToken,
    /// 已写输出条目：取消清理仅删除取消置位后写出的（在途/未完成项），
    /// 取消前已完成项输出保留。
    written: Mutex<Vec<WrittenEntry>>,
}

/// 已写输出条目。
#[derive(Debug, Clone)]
struct WrittenEntry {
    path: PathBuf,
    /// 写盘是否发生在取消置位之前（true → 取消时保留输出）。
    pre_cancel: bool,
}

/// 每文件执行结果（闭包内归一化，供批结束聚合）。
enum FileOutcome {
    /// 成功写出（取消前完成 → 输出保留；取消后完成 → 输出被清理）。
    Done { file_id: Uuid },
    /// 重试耗尽仍失败。
    Failed(Uuid, String),
    /// 取消（未启动或未写出，无输出可清理）。
    Cancelled,
}

pub struct BatchScheduler {
    pub registry: Arc<CodecRegistry>,
    /// 共享 OpRegistry（BatchScheduler::new 内 register_all 构建一次）。
    pub op_registry: Arc<OpRegistry>,
    /// 当前运行批次控制（run 置入、返回前清除）。取消/暂停/恢复按 batch_id
    /// 寻址；批次间状态隔离（每个 run 实例独立令牌与 written 列表）。
    /// Arc 包装：所有 Clone 句柄共享同一槽位——从任意句柄都能控制运行中批次。
    active: Arc<Mutex<Option<Arc<ActiveBatch>>>>,
    pub progress: ProgressChannel,
    /// 日志回调：(code, fields_json)。tui 层转换 LogEntry 入环。
    /// Mutex 包装以便 `&self` 设置（scheduler 常驻 Arc<AppStateHandle>）。
    pub on_log: Mutex<Option<Arc<LogCallback>>>,
    /// 最近一次发送的进度快照（pause/resume 补发状态事件依据——暂停/恢复
    /// 时刻没有逐文件完成事件，前端 isPaused 状态由补发消息驱动）。
    last_progress: Arc<Mutex<Option<BatchProgress>>>,
}

/// 日志回调签名：(code, fields_json)。
pub type LogCallback = dyn Fn(&str, serde_json::Value) + Send + Sync;

impl Clone for BatchScheduler {
    fn clone(&self) -> Self {
        Self {
            registry: Arc::clone(&self.registry),
            op_registry: Arc::clone(&self.op_registry),
            active: Arc::clone(&self.active),
            progress: self.progress.clone(),
            on_log: Mutex::new(
                self.on_log
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone(),
            ),
            last_progress: Arc::clone(&self.last_progress),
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
            active: Arc::new(Mutex::new(None)),
            progress: ProgressChannel::new(256),
            on_log: Mutex::new(None),
            last_progress: Arc::new(Mutex::new(None)),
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

    /// 取消当前运行批次。batch_id 为空 → 作用于运行中的批次；非空 → 仅当
    /// 与运行中批次匹配时生效（返回是否命中）。
    pub fn cancel(&self, batch_id: Option<Uuid>) -> bool {
        let guard = self.active.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_ref() {
            Some(ab) if batch_id.is_none() || Some(ab.batch_id) == batch_id => {
                ab.cancel.cancel();
                true
            }
            _ => false,
        }
    }

    /// Pause batch processing（文件粒度：当前文件完成后暂停新任务启动）。
    /// 返回是否命中运行中批次（语义同 [`Self::cancel`]）。
    ///
    /// 命中时基于最近进度快照补发 `paused` 状态事件（F10：暂停时刻没有
    /// 逐文件完成事件，前端 isPaused 依赖该消息，不再被后续 running 事件
    /// 回滚）。
    pub fn pause(&self, batch_id: Option<Uuid>) -> bool {
        let hit = self.cancel_map(batch_id, |ab| ab.pause.pause());
        if hit {
            tracing::info!(code = "batch_paused", "batch paused");
            self.send_state_event(batch_id, BatchProgressState::Paused);
        }
        hit
    }

    /// Resume batch processing。返回是否命中运行中批次。
    pub fn resume(&self, batch_id: Option<Uuid>) -> bool {
        let hit = self.cancel_map(batch_id, |ab| ab.pause.resume());
        if hit {
            tracing::info!(code = "batch_resumed", "batch resumed");
            self.send_state_event(batch_id, BatchProgressState::Running);
        }
        hit
    }

    /// 基于最近进度快照补发状态事件（pause/resume 用；快照为空——尚无
    /// 逐文件进度——则跳过）。
    fn send_state_event(&self, batch_id: Option<Uuid>, state: BatchProgressState) {
        let guard = self.last_progress.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(mut p) = guard.clone() {
            if batch_id.is_none() || Some(p.batch_id) == batch_id {
                p.state = state;
                p.current_file = None;
                self.progress.send(p);
            }
        }
    }

    /// 对匹配 batch_id 的活动批次执行动作；返回是否命中。
    fn cancel_map(&self, batch_id: Option<Uuid>, f: impl FnOnce(&ActiveBatch)) -> bool {
        let guard = self.active.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_ref() {
            Some(ab) if batch_id.is_none() || Some(ab.batch_id) == batch_id => {
                f(ab);
                true
            }
            _ => false,
        }
    }

    /// 当前运行批次（batch_id 匹配时）是否处于暂停。
    pub fn is_paused(&self, batch_id: Option<Uuid>) -> bool {
        let guard = self.active.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_ref() {
            Some(ab) if batch_id.is_none() || Some(ab.batch_id) == batch_id => {
                ab.pause.is_paused()
            }
            _ => false,
        }
    }

    /// 已写输出路径快照（取消清理测试用；仅当前运行批次）。
    pub fn written_paths(&self) -> Vec<PathBuf> {
        let guard = self.active.lock().unwrap_or_else(|p| p.into_inner());
        match guard.as_ref() {
            Some(ab) => ab
                .written
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .iter()
                .map(|e| e.path.clone())
                .collect(),
            None => Vec::new(),
        }
    }

    /// 清理取消批次中"未完成项"的输出（取消前已完成项输出保留——文档
    /// "已完成保留"）。返回删除成功的路径。
    pub fn cleanup_written(&self) -> Vec<PathBuf> {
        let mut guard = self.active.lock().unwrap_or_else(|p| p.into_inner());
        let mut removed = Vec::new();
        if let Some(ab) = guard.as_mut() {
            let mut written = ab.written.lock().unwrap_or_else(|p| p.into_inner());
            let mut kept = Vec::new();
            for e in written.drain(..) {
                if e.pre_cancel {
                    // 取消前已完成项：输出保留
                    kept.push(e);
                } else {
                    let _ = std::fs::remove_file(&e.path);
                    removed.push(e.path);
                }
            }
            *written = kept;
        }
        removed
    }

    /// Run batch: per-file parallel via a bounded rayon pool（并发上限 =
    /// params.concurrency，替代全局池的裸 par_iter），per-layer parallel
    /// inside DAG。每个文件失败隔离并按 retry_count/retry_delay_sec 自动
    /// 重试；on_error 策略（'pause'/'skip'/'continue'）在文件最终失败时
    /// 生效。返回 [`BatchRunOutcome`]（取消不再返回 Err）。
    ///
    /// 取消语义为**文件粒度**：取消时正在执行的文件继续跑完（不中途打断），
    /// 尚未启动的文件不再启动；取消前已完成项的输出保留（文档"已完成保留"），
    /// 在途项的输出由 `cleanup_written` 清理。
    ///
    /// 批次隔离：cancel/pause 令牌与 written 列表均为本次 run 实例持有，
    /// 返回前释放——并发批次互不干扰，下一批不受残留状态影响。
    pub async fn run(
        &self,
        batch_id: Uuid,
        preset: Arc<Preset>,
        file_paths: Vec<(Uuid, PathBuf, PathBuf)>, // (file_id, src, dst)
        params: &BatchProcessParams,
    ) -> Result<BatchRunOutcome, BatchError> {
        // 批次实例控制：先占位（已有一个运行批次 → AlreadyRunning，防并发
        // 批次共享调度器资源）；run 结束时清除。
        let control = Arc::new(ActiveBatch {
            batch_id,
            cancel: CancelToken::new(),
            pause: PauseToken::new(),
            written: Mutex::new(Vec::new()),
        });
        {
            let mut active = self.active.lock().unwrap_or_else(|p| p.into_inner());
            if active.is_some() {
                return Err(BatchError::AlreadyRunning(batch_id));
            }
            *active = Some(Arc::clone(&control));
        }

        let registry = Arc::clone(&self.registry);
        let op_registry = Arc::clone(&self.op_registry);
        let total = file_paths.len();
        let started = std::time::Instant::now();
        let handle = Handle::current();
        // 逐文件实时进度（spec §8.2）：broadcast sender 克隆进 par_iter 闭包。
        let progress = self.progress.clone();
        // 日志回调克隆（闭包内逐文件日志，携带 batch_id 供阶段推导过滤）。
        let on_log = self.on_log.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let log_cb = move |code: &str, fields: serde_json::Value| {
            if let Some(cb) = on_log.as_ref() {
                cb(code, fields);
            }
        };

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

        // 进度计数与逐文件状态：锁内推进并发送，保证 done 序列与发送顺序
        // 一致（单调不减）；statuses 供 batch_status 按 file_id 真实标注
        // （并行完成顺序与索引无关，索引序推导在并发下失真——F13）。
        let run_state = Arc::new(Mutex::new(RunState::default()));
        // 终态消息读取最终快照用（原 Arc 随 spawn_blocking 闭包移入）
        let run_state_after = Arc::clone(&run_state);
        // 最近进度快照（pause/resume 补发状态事件的数据源；Arc 共享进闭包）
        let last_progress = Arc::clone(&self.last_progress);

        let control_inner = Arc::clone(&control);
        // 参数值预先提取（引用不能移入 'static 闭包）
        let concurrency = params.concurrency.max(1) as usize;
        let retry_count = params.retry_count;
        let retry_delay_sec = params.retry_delay_sec;
        let on_error = params.on_error.clone();
        let join = tokio::task::spawn_blocking(move || {
            // 受限并发：按 params.concurrency 构建独立 rayon 池（不再用
            // 全局池裸 par_iter，全局池线程数不受控）。
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(concurrency)
                .build()
                .map_err(|e| BatchError::Internal(e.to_string()))?;
            pool.install(|| -> Result<Vec<FileOutcome>, BatchError> {
                Ok(file_paths
                    .par_iter()
                    .map(|(file_id, src, dst)| {
                        // 暂停：文件粒度（paused 时轮询等待，不启动新文件）
                        while control_inner.pause.is_paused()
                            && !control_inner.cancel.is_cancelled()
                        {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        if control_inner.cancel.is_cancelled() {
                            return FileOutcome::Cancelled;
                        }
                        let task = BatchTask {
                            file_id: *file_id,
                            source_path: src.clone(),
                            output_path: dst.clone(),
                            registry: Arc::clone(&registry),
                            op_registry: Arc::clone(&op_registry),
                        };
                        // 每文件自动重试：'skip' 策略不重试，否则最多
                        // retry_count 次，每次重试前等待 retry_delay_sec
                        //（等待期间保持响应取消）。
                        let max_attempts = retry_count.saturating_add(1).max(1) as usize;
                        let mut attempt = 0usize;
                        let result = loop {
                            if control_inner.cancel.is_cancelled() {
                                break None; // 取消：不再启动新任务
                            }
                            let r = handle.block_on(task.run(&preset));
                            if r.error.is_none()
                                || attempt + 1 >= max_attempts
                                || on_error == "skip"
                            {
                                break Some(r);
                            }
                            log_cb(
                                "batch_file_retry",
                                serde_json::json!({
                                    "batch_id": batch_id,
                                    "file_id": file_id,
                                    "attempt": attempt + 1,
                                }),
                            );
                            let deadline = std::time::Instant::now()
                                + Duration::from_secs(retry_delay_sec as u64);
                            while std::time::Instant::now() < deadline {
                                if control_inner.cancel.is_cancelled() {
                                    break;
                                }
                                std::thread::sleep(Duration::from_millis(10));
                            }
                            attempt += 1;
                        };
                        let Some(result) = result else {
                            return FileOutcome::Cancelled;
                        };
                        // on_error='pause'：文件最终失败 → 暂停批次（后续
                        // 文件等待用户恢复，'pause' 策略语义）。
                        if result.error.is_some() && on_error == "pause" {
                            control_inner.pause.pause();
                            tracing::warn!(
                                code = "batch_paused_on_error",
                                batch_id = %batch_id,
                                file_id = %file_id,
                                "batch paused after file error (on_error=pause)"
                            );
                        }
                        let outcome = if result.error.is_none() {
                            // 写盘在取消置位前完成 → 输出保留（已完成保留语义）
                            let pre_cancel = !control_inner.cancel.is_cancelled();
                            if let Ok(mut w) = control_inner.written.lock() {
                                w.push(WrittenEntry {
                                    path: dst.clone(),
                                    pre_cancel,
                                });
                            }
                            // 逐文件成功日志（携带 batch_id——阶段推导据此过滤，
                            // 不受并发预览/前一批次日志污染——F13-8）
                            log_cb(
                                "write_done",
                                serde_json::json!({
                                    "batch_id": batch_id,
                                    "file_id": file_id,
                                    "path": dst,
                                }),
                            );
                            FileOutcome::Done { file_id: *file_id }
                        } else {
                            let err = result
                                .error
                                .as_ref()
                                .map(|e| e.to_string())
                                .unwrap_or_default();
                            log_cb(
                                "batch_file_failed",
                                serde_json::json!({
                                    "batch_id": batch_id,
                                    "file_id": file_id,
                                    "error": err,
                                }),
                            );
                            FileOutcome::Failed(*file_id, err)
                        };
                        // 逐文件实时进度（spec §8.2）：done 单调、携带
                        // 逐文件状态快照（batch_status 真实标注依据）与
                        // 真实 elapsed/eta（前端进度面板不再收到硬编码 0）。
                        if let Ok(mut rs) = run_state.lock() {
                            rs.done += 1;
                            let status = if result.error.is_none() {
                                "done"
                            } else {
                                "failed"
                            };
                            rs.statuses.insert(*file_id, status.to_string());
                            if result.error.is_none() {
                                rs.success += 1;
                            } else {
                                rs.failed += 1;
                            }
                            let item_statuses: Vec<FileStatus> = rs
                                .statuses
                                .iter()
                                .map(|(fid, s)| FileStatus {
                                    file_id: *fid,
                                    status: s.clone(),
                                })
                                .collect();
                            let elapsed_ms = started.elapsed().as_millis() as u64;
                            // 线性外推 ETA（与 batch_status 同源算法）
                            let eta_ms = if rs.done > 0 && rs.done < total {
                                let per_file = elapsed_ms as f64 / rs.done as f64;
                                Some((per_file * (total - rs.done) as f64) as u64)
                            } else {
                                None
                            };
                            let msg = BatchProgress {
                                batch_id,
                                state: if control_inner.pause.is_paused() {
                                    BatchProgressState::Paused
                                } else {
                                    BatchProgressState::Running
                                },
                                done: rs.done,
                                total,
                                current_file: Some(*file_id),
                                success: rs.success,
                                failed: rs.failed,
                                item_statuses,
                                elapsed_ms,
                                eta_ms,
                            };
                            progress.send(msg.clone());
                            // 快照：pause/resume 补发状态事件的数据源
                            if let Ok(mut lp) = last_progress.lock() {
                                *lp = Some(msg);
                            }
                        }
                        outcome
                    })
                    .collect())
            })
        })
        .await;

        // 无论 join 结果如何，先释放活动批次（令牌与 written 列表随实例释放，
        // 后续批次不受影响；run 返回时暂停/取消标志随实例一并复位）。
        *self.active.lock().unwrap_or_else(|p| p.into_inner()) = None;

        // 外层 JoinError → Internal（非取消）；内层为闭包的 BatchError（池构建失败）
        let outcomes: Vec<FileOutcome> =
            join.map_err(|e| BatchError::Internal(e.to_string()))??;

        let cancelled = control.cancel.is_cancelled();
        let mut done_files: Vec<Uuid> = Vec::new();
        let mut failed_files: Vec<(Uuid, String)> = Vec::new();
        for o in &outcomes {
            match o {
                FileOutcome::Done { file_id } => done_files.push(*file_id),
                FileOutcome::Failed(id, e) => failed_files.push((*id, e.clone())),
                FileOutcome::Cancelled => {}
            }
        }

        // 终态进度消息（F10：无终态 → 前端 isRunning 永不复位）。基于最终
        // run_state 快照（逐项状态完整）；state 按取消/完成标注，elapsed
        // 取批启动到此刻的真实耗时，终态无 ETA。
        {
            let rs = run_state_after.lock().unwrap_or_else(|p| p.into_inner());
            let item_statuses: Vec<FileStatus> = rs
                .statuses
                .iter()
                .map(|(fid, s)| FileStatus {
                    file_id: *fid,
                    status: s.clone(),
                })
                .collect();
            let terminal_msg = BatchProgress {
                batch_id,
                state: if cancelled {
                    BatchProgressState::Cancelled
                } else {
                    BatchProgressState::Completed
                },
                done: rs.done,
                total,
                current_file: None,
                success: rs.success,
                failed: rs.failed,
                item_statuses,
                elapsed_ms: started.elapsed().as_millis() as u64,
                // 线性外推只在运行中有效
                eta_ms: None,
            };
            self.progress.send(terminal_msg.clone());
            if let Ok(mut lp) = self.last_progress.lock() {
                *lp = Some(terminal_msg);
            }
        }

        if cancelled {
            // 取消：已写输出仅清理"取消后完成"项（在途），取消前已完成项保留。
            let cleaned = self.cleanup_written();
            let cleaned_list: Vec<String> =
                cleaned.iter().map(|p| p.display().to_string()).collect();
            tracing::warn!(
                code = "batch_cancelled",
                batch_id = %batch_id,
                done = done_files.len(),
                total = total,
                cleaned_files = ?cleaned_list,
                "batch cancelled, cleaned partial outputs"
            );
            self.log(
                "batch_cancelled",
                serde_json::json!({
                    "batch_id": batch_id, "done": done_files.len(), "total": total,
                    "cleaned_files": cleaned_list,
                }),
            );
            return Ok(BatchRunOutcome {
                cancelled: true,
                done: done_files,
                failed: failed_files,
            });
        }

        tracing::info!(
            code = "batch_completed",
            batch_id = %batch_id,
            success = done_files.len(),
            failed = failed_files.len(),
            duration_ms = started.elapsed().as_millis() as u64,
            "batch completed"
        );
        self.log(
            "batch_completed",
            serde_json::json!({
                "batch_id": batch_id, "success": done_files.len(), "failed": failed_files.len(),
                "duration_ms": started.elapsed().as_millis() as u64,
            }),
        );

        Ok(BatchRunOutcome {
            cancelled: false,
            done: done_files,
            failed: failed_files,
        })
    }
}

/// 进度计数与逐文件状态（锁内推进并发送）。
#[derive(Default)]
struct RunState {
    done: usize,
    success: usize,
    failed: usize,
    /// file_id → done|failed（batch_status 按真实逐项状态标注）。
    statuses: HashMap<Uuid, String>,
}
