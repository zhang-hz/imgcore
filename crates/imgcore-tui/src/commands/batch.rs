use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

use imgcore_tasks::BatchProgress;

// ===== Task 5.3: batch.start =====

#[derive(Deserialize)]
pub struct BatchStartRequest {
    pub preset_id: Uuid,
    pub file_ids: Vec<Uuid>,
    pub concurrency: Option<u32>,
    pub retry_count: Option<u32>,
    pub retry_delay_sec: Option<u32>,
    pub on_error: Option<String>,
    pub output_dir: Option<String>,
}

#[tauri::command]
pub async fn batch_start(
    req: BatchStartRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let batch_id = Uuid::new_v4();
    let output_dir = req.output_dir.unwrap_or_else(|| ".".into());

    let preset_arc = {
        let state = wrapper.0.state.read();
        let preset = state
            .presets
            .iter()
            .find(|p| p.id == req.preset_id)
            .ok_or_else(|| crate::api_err!("preset_not_found", ""))?
            .clone();
        Arc::new(preset)
    };

    let paths: Vec<(Uuid, PathBuf, PathBuf)> = {
        let state = wrapper.0.state.read();
        req.file_ids
            .iter()
            .map(|id| {
                state
                    .library
                    .file(*id)
                    .map(|f| {
                        let filename = f
                            .path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        (*id, f.path.clone(), PathBuf::from(&output_dir).join(filename))
                    })
                    .ok_or_else(|| {
                        crate::api_err!("file_not_found", format!("file {} not found", id))
                    })
            })
            .collect::<Result<Vec<_>, _>>()?
    };

    wrapper
        .0
        .batch_scheduler
        .run(batch_id, preset_arc, paths)
        .await
        .map_err(|e| crate::api_err!("batch_error", e.to_string()))?;

    Ok(batch_id)
}

// ===== Task 5.3: batch.cancel =====

#[tauri::command]
pub async fn batch_cancel(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.batch_scheduler.cancel();
    Ok(())
}

// ===== Task 5.4: batch.pause / batch.resume =====

#[tauri::command]
pub async fn batch_pause(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.batch_scheduler.pause();
    Ok(())
}

#[tauri::command]
pub async fn batch_resume(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    wrapper.0.batch_scheduler.resume();
    Ok(())
}

// ===== Task 5.5: batch.status =====

#[derive(Serialize)]
pub struct BatchFullStatus {
    pub batch_id: Uuid,
    pub state: String,
    pub items: Vec<BatchItemStatus>,
    pub total: u32,
    pub done: u32,
    pub success: u32,
    pub failed: u32,
    pub started_at: Option<i64>,
    pub elapsed_sec: Option<u64>,
    pub eta_sec: Option<u64>,
}

#[derive(Serialize)]
pub struct BatchItemStatus {
    pub file_id: Uuid,
    pub file_name: String,
    pub status: String,
    pub progress: f32,
    pub error: Option<String>,
    pub duration_ms: Option<u64>,
}

#[tauri::command]
pub async fn batch_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<BatchFullStatus> {
    let mut rx = wrapper.0.progress.subscribe();
    let progress = rx.try_recv().unwrap_or(BatchProgress {
        batch_id: Uuid::nil(),
        done: 0,
        total: 0,
        current_file: None,
        success: 0,
        failed: 0,
    });

    Ok(BatchFullStatus {
        batch_id: progress.batch_id,
        state: "idle".into(),
        items: vec![],
        total: progress.total as u32,
        done: progress.done as u32,
        success: progress.success as u32,
        failed: progress.failed as u32,
        started_at: None,
        elapsed_sec: None,
        eta_sec: None,
    })
}

// ===== Task 5.6: batch.retry =====

#[derive(Deserialize)]
pub struct BatchRetryRequest {
    pub batch_id: Uuid,
    pub file_ids: Vec<Uuid>,
}

#[tauri::command]
pub async fn batch_retry(
    req: BatchRetryRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = (req, wrapper);
    Ok(())
}

// ===== Task 5.7: batch.params =====

#[derive(Serialize, Deserialize)]
pub struct BatchProcessParams {
    pub concurrency: u32,
    pub retry_count: u32,
    pub retry_delay_sec: u32,
    pub on_error: String,
}

#[tauri::command]
pub async fn batch_params() -> ApiResult<BatchProcessParams> {
    Ok(BatchProcessParams {
        concurrency: 4,
        retry_count: 3,
        retry_delay_sec: 5,
        on_error: "pause".into(),
    })
}
