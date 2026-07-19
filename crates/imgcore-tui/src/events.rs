#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_tasks::BatchProgress;
use serde::Serialize;
use uuid::Uuid;

/// Events emitted by the Tauri backend to the frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress {
        progress: BatchProgress,
    },
    PreviewUpdated {
        node_id: Uuid,
        image_id: Uuid,
        status: String,
    },
    ThumbnailReady {
        file_id: Uuid,
        size: String,
        image_id: Uuid,
    },
    LogError {
        file_id: Option<Uuid>,
        error: String,
    },
    StateChanged {
        state_kind: String,
    },
    SettingsChanged,
}

/// Payload for error events.
#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub file_id: Option<Uuid>,
    pub error: String,
}
