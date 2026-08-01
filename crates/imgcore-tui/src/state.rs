use crate::log_buffer::LogBuffer;
use imgcore_io::CodecRegistry;
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_state::{AppState, Persister};
use imgcore_tasks::{BatchProgress, BatchScheduler, CancelToken, ProgressChannel};
use imgcore_thumb::{ThumbnailCache, ThumbnailGenerator};
use parking_lot::{Mutex, RwLock};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::time::{interval, Duration};
use uuid::Uuid;

/// Batch 历史类型（定义在 imgcore-state 以便 AppState 持久化；此处重导出
/// 保持测试与命令的 `imgcore_tui::state::batch` 路径）。
pub mod batch {
    pub use imgcore_state::batch::{cap_history, BatchProcessParams, BatchRecord, ItemRecord};
}

/// pipeline 执行状态（真实来源，替换硬编码 idle）。
#[derive(Debug, Clone, Default)]
pub struct PipelineRunState {
    pub state: String, // "idle" | "running" | "done" | "error"
    pub execution_id: Option<Uuid>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub error_summary: Option<String>,
}

/// Newtype wrapper so Tauri can manage the shared app handle.
pub struct AppStateWrapper(pub Arc<AppStateHandle>);

/// Wraps all long-lived subsystems for the Tauri application.
pub struct AppStateHandle {
    pub state: Arc<RwLock<AppState>>,
    pub persister: Arc<Persister>,
    pub registry: Arc<CodecRegistry>,
    pub thumb_cache: ThumbnailCache,
    pub thumb_gen: ThumbnailGenerator,
    pub batch_scheduler: BatchScheduler,
    /// batch_status 轮询复用同一 broadcast 订阅者（新订阅者看不到订阅前的
    /// 消息——tokio broadcast 语义），懒创建；drain 后取最新进度快照。
    pub progress_rx: Mutex<Option<tokio::sync::broadcast::Receiver<BatchProgress>>>,
    pub progress: ProgressChannel,
    pub cancel: CancelToken,
    pub state_path: PathBuf,
    pub dirty: Arc<AtomicBool>,
    pub op_registry: Arc<OpRegistry>,
    pub pipeline_state: Arc<RwLock<PipelineRunState>>,
    /// 日志环（T3a）。main.rs 在 setup 前用 `init_logging` 的 buffer 替换；
    /// batch_status 据此推导 stages，进度事件据此附加 logs 增量。
    pub log_buffer: Arc<LogBuffer>,
}

impl AppStateHandle {
    pub fn new(state_path: PathBuf) -> Self {
        let persister = Arc::new(Persister::new(&state_path));
        let state = AppState::new();
        let thumb_cache = ThumbnailCache::new(100);
        let thumb_gen = ThumbnailGenerator::new(thumb_cache.clone());
        // G10：全量注册内置 codec（std/raw/jxl/avif/heif），否则 registry.read/write 全部 Unsupported
        let mut codec_registry = CodecRegistry::new();
        imgcore_io::registry::register_all_builtin(&mut codec_registry);
        let registry = Arc::new(codec_registry);
        let batch_scheduler = BatchScheduler::new(Arc::clone(&registry));
        let mut op_registry = OpRegistry::new();
        register_all(&mut op_registry);
        // 旧 id 别名不在此注册：由 imgcore_tasks::execution::resolve_op_id
        // （spec §17）在恢复时统一解析，此处只注册真实算子。
        let op_registry = Arc::new(op_registry);
        Self {
            state: Arc::new(RwLock::new(state)),
            persister,
            registry,
            thumb_cache,
            thumb_gen,
            batch_scheduler,
            progress_rx: Mutex::new(None),
            progress: ProgressChannel::new(256),
            cancel: CancelToken::new(),
            state_path,
            dirty: Arc::new(AtomicBool::new(false)),
            op_registry,
            pipeline_state: Arc::new(RwLock::new(PipelineRunState::default())),
            log_buffer: Arc::new(LogBuffer::new(512)),
        }
    }

    pub async fn save(&self) -> imgcore_state::StateResult<()> {
        let snapshot = self.state.read().clone();
        self.persister.save(&snapshot).await
    }

    pub async fn load(&self) -> imgcore_state::StateResult<()> {
        let loaded = self.persister.load().await?;
        *self.state.write() = loaded;
        Ok(())
    }

    pub fn start_auto_save(&self) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(30));
            loop {
                ticker.tick().await;
                if this.dirty.load(Ordering::Acquire) {
                    let _ = this.save().await;
                    this.dirty.store(false, Ordering::Release);
                }
            }
        });
    }
}

/// preview_updated 日志增量游标（spec §16）：与 batch_progress 任务/日志桥
/// 各自独立的 drain 游标——同一日志环多读者，互不消费；进程级共享，
/// 跨 AppStateHandle 克隆保持一致。仅 tauri-backend 特性使用（无特性构建
/// 不编译，避免 dead_code 警告）。
#[cfg(feature = "tauri-backend")]
static PREVIEW_LAST_LOG_SEQ: std::sync::OnceLock<std::sync::Mutex<u64>> =
    std::sync::OnceLock::new();

#[cfg(feature = "tauri-backend")]
impl AppStateHandle {
    /// 发射 preview_updated，并附带自上次 preview 事件以来新落环的日志增量
    /// （spec §16；与 main.rs batch_progress 的 drain_since(last_seq) 同一模式）。
    pub fn emit_preview_updated(
        &self,
        app: &tauri::AppHandle,
        node_id: Uuid,
        image_id: Uuid,
        status: impl Into<String>,
        image_url: Option<String>,
    ) {
        use tauri::Emitter;
        let cursor = PREVIEW_LAST_LOG_SEQ.get_or_init(|| std::sync::Mutex::new(0));
        let mut last_seq = cursor.lock().unwrap_or_else(|p| p.into_inner());
        let logs: Vec<crate::log_buffer::LogEntry> = self
            .log_buffer
            .drain_since(*last_seq)
            .into_iter()
            .map(|(s, e)| {
                *last_seq = s;
                e
            })
            .collect();
        let _ = app.emit(
            "app_event",
            crate::events::AppEvent::PreviewUpdated {
                node_id,
                image_id,
                status: status.into(),
                image_url,
                logs,
            },
        );
    }
}

impl Clone for AppStateHandle {
    fn clone(&self) -> Self {
        Self {
            state: Arc::clone(&self.state),
            persister: Arc::clone(&self.persister),
            registry: Arc::clone(&self.registry),
            thumb_cache: self.thumb_cache.clone(),
            thumb_gen: ThumbnailGenerator::new(self.thumb_cache.clone()),
            batch_scheduler: BatchScheduler::new(Arc::clone(&self.registry)),
            // 克隆会新建 scheduler（新 progress 通道），接收器懒重建
            progress_rx: Mutex::new(None),
            progress: ProgressChannel::new(256),
            cancel: self.cancel.clone(),
            state_path: self.state_path.clone(),
            dirty: self.dirty.clone(),
            op_registry: Arc::clone(&self.op_registry),
            pipeline_state: Arc::clone(&self.pipeline_state),
            log_buffer: Arc::clone(&self.log_buffer),
        }
    }
}
