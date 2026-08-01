use crate::log_buffer::LogEntry;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct StageInfo {
    pub name: String,
    pub state: String,
    pub progress: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress {
        batch_id: Uuid,
        state: String,
        done: u32,
        total: u32,
        success: u32,
        failed: u32,
        current_file: Option<String>,
        stages: Vec<StageInfo>,
        elapsed_sec: u64,
        eta_sec: Option<u64>,
    },
    PreviewUpdated {
        node_id: Uuid,
        image_id: Uuid,
        status: String,
        image_url: Option<String>,
    },
    ThumbnailReady {
        file_id: Uuid,
        size: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        image_url: Option<String>,
    },
    LogError {
        file_id: Option<Uuid>,
        error: String,
        severity: String,
        timestamp: i64,
    },
    StateChanged {
        state_kind: String,
    },
    SettingsChanged,
    LogEntry {
        entry: LogEntry,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub file_id: Option<Uuid>,
    pub error: String,
    pub severity: String,
    pub timestamp: i64,
}
