use crate::batch::BatchRecord;
use crate::{FileEntry, FileLibrary, Preset, Settings};
use imgcore_dag::PersistedGraph;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const STATE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub version: u32,
    /// Active DAG pipeline being edited (saved on save, loaded on load)
    pub active_pipeline: Option<PersistedGraph>,
    pub presets: Vec<Preset>,
    pub library: FileLibrary,
    pub settings: Settings,
    pub last_batch: Option<BatchSnapshot>,
    /// 前端当前选中的文件（由 `files_select` 命令写入；pipeline_execute 的
    /// 活动文件来源，未选中时为 None → no_active_file 错误）。
    #[serde(default)]
    pub active_file_id: Option<Uuid>,
    /// Batch 历史（保留最近 10 条，T4b）。`#[serde(default)]` 兼容旧状态文件。
    #[serde(default)]
    pub batch_history: Vec<BatchRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSnapshot {
    pub batch_id: uuid::Uuid,
    pub preset_id: uuid::Uuid,
    pub total: usize,
    pub done: usize,
    pub failed: usize,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            version: STATE_VERSION,
            presets: Vec::new(),
            library: FileLibrary::new(),
            settings: Settings::default(),
            last_batch: None,
            active_pipeline: None,
            active_file_id: None,
            batch_history: Vec::new(),
        }
    }

    pub fn get_preset(&self, id: uuid::Uuid) -> Option<&Preset> {
        self.presets.iter().find(|p| p.id == id)
    }

    /// 当前活动文件（`active_file_id` 在 library 中对应的条目；未选中返回 None）。
    pub fn active_file(&self) -> Option<&FileEntry> {
        self.active_file_id.and_then(|id| self.library.file(id))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
