use crate::{FileLibrary, Preset, Settings};
use imgcore_dag::PersistedGraph;
use serde::{Deserialize, Serialize};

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
        }
    }

    pub fn get_preset(&self, id: uuid::Uuid) -> Option<&Preset> {
        self.presets.iter().find(|p| p.id == id)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
