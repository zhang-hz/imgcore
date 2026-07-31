use crate::error::ApiResult;
use crate::events::StageInfo;
use crate::AppStateWrapper;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

// ===== batch.start =====

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchParamsInput {
    pub concurrency: Option<u32>,
    pub retry_count: Option<u32>,
    pub retry_delay_sec: Option<u32>,
    pub on_error: Option<String>,
    pub output_dir: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchStartRequest {
    pub preset_id: Uuid,
    pub file_ids: Vec<Uuid>,
    pub params: Option<BatchParamsInput>,
}

#[tauri::command]
pub async fn batch_start(
    req: BatchStartRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let batch_id = Uuid::new_v4();
    let params = req.params.unwrap_or(BatchParamsInput {
        concurrency: None,
        retry_count: None,
        retry_delay_sec: None,
        on_error: None,
        output_dir: None,
    });
    let output_dir = params.output_dir.unwrap_or_else(|| ".".into());

    let preset_arc = {
        let state = wrapper.0.state.read();
        let preset = state
            .presets
            .iter()
            .find(|p| p.id == req.preset_id)
            .ok_or_else(|| crate::api_err!("preset_not_found", "preset not found"))?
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
                        let filename = f.path.file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        (*id, f.path.clone(), PathBuf::from(&output_dir).join(filename))
                    })
                    .ok_or_else(|| crate::api_err!("file_not_found", format!("file {} not found", id)))
            })
            .collect::<Result<Vec<_>, _>>()?
    };

    wrapper.0.batch_scheduler.run(batch_id, preset_arc, paths).await
        .map_err(|e| crate::api_err!("batch_error", e.to_string()))?;

    Ok(batch_id)
}

#[tauri::command]
pub async fn batch_cancel(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.cancel();
    Ok(())
}

#[tauri::command]
pub async fn batch_pause(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.pause();
    Ok(())
}

#[tauri::command]
pub async fn batch_resume(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.resume();
    Ok(())
}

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
    pub stages: Vec<StageInfo>,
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
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<BatchFullStatus> {
    let _ = batch_id;
    let state = wrapper.0.state.read();
    let snapshot = state.last_batch.clone();
    match snapshot {
        Some(batch) => Ok(BatchFullStatus {
            batch_id: batch.batch_id,
            state: "idle".into(),
            items: vec![],
            total: batch.total as u32,
            done: batch.done as u32,
            success: (batch.done - batch.failed) as u32,
            failed: batch.failed as u32,
            started_at: None,
            elapsed_sec: None,
            eta_sec: None,
            stages: vec![],
        }),
        None => Ok(BatchFullStatus {
            batch_id: Uuid::nil(),
            state: "idle".into(),
            items: vec![],
            total: 0,
            done: 0,
            success: 0,
            failed: 0,
            started_at: None,
            elapsed_sec: None,
            eta_sec: None,
            stages: vec![],
        }),
    }
}

#[tauri::command]
pub async fn batch_retry(
    batch_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = (batch_id, file_ids, wrapper);
    Ok(())
}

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
