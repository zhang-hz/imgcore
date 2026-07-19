#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_io::CodecRegistry;
use imgcore_state::{AppState, Persister};
use imgcore_tasks::{BatchScheduler, CancelToken, ProgressChannel};
use imgcore_thumb::{ThumbnailCache, ThumbnailGenerator};
use parking_lot::RwLock;
use std::path::PathBuf;
use std::sync::Arc;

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
    pub progress: ProgressChannel,
    pub cancel: CancelToken,
    pub state_path: PathBuf,
}

impl AppStateHandle {
    pub fn new(state_path: PathBuf) -> Self {
        let persister = Arc::new(Persister::new(&state_path));
        let state = AppState::new();
        let thumb_cache = ThumbnailCache::new(100);
        let thumb_gen = ThumbnailGenerator::new(thumb_cache.clone());
        let registry = Arc::new(CodecRegistry::new());
        let batch_scheduler = BatchScheduler::new(Arc::clone(&registry));
        Self {
            state: Arc::new(RwLock::new(state)),
            persister,
            registry,
            thumb_cache,
            thumb_gen,
            batch_scheduler,
            progress: ProgressChannel::new(256),
            cancel: CancelToken::new(),
            state_path,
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
            progress: ProgressChannel::new(256),
            cancel: self.cancel.clone(),
            state_path: self.state_path.clone(),
        }
    }
}
