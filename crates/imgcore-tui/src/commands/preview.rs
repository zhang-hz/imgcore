use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use tauri::{Emitter, State};
use uuid::Uuid;

static RENDER_STATES: OnceLock<std::sync::Mutex<HashMap<Uuid, PreviewStatus>>> = OnceLock::new();

fn render_states() -> &'static std::sync::Mutex<HashMap<Uuid, PreviewStatus>> {
    RENDER_STATES.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

#[derive(Serialize, Clone)]
pub struct PreviewStatus {
    pub state: String,
    pub progress: Option<f32>,
    pub image_id: Option<Uuid>,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn preview_request(
    file_id: Uuid,
    _pipeline_id: Option<Uuid>,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let render_id = Uuid::new_v4();

    {
        let state = wrapper.0.state.read();
        state.library.file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?;
    }

    {
        let mut states = render_states().lock()
            .map_err(|e| api_err!("internal_error", format!("render states lock poisoned: {e}")))?;
        states.insert(render_id, PreviewStatus {
            state: "rendering".into(),
            progress: Some(0.0),
            image_id: None,
            error: None,
        });
    }

    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": file_id,
        "status": "recomputing",
        "image_url": null,
    }));

    let app_clone = app.clone();
    let rid = render_id;
    let fid = file_id;
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        if let Ok(mut states) = render_states().lock() {
            if let Some(status) = states.get_mut(&rid) {
                status.state = "done".into();
                status.progress = Some(1.0);
                status.image_id = Some(fid);
            }
            states.remove(&rid);  // Clean up after reading
        }
        let _ = app_clone.emit("app_event", serde_json::json!({
            "kind": "preview_updated",
            "node_id": Uuid::nil(),
            "image_id": fid,
            "status": "ok",
            "image_url": null,
        }));
    });

    Ok(render_id)
}

#[tauri::command]
pub async fn preview_status(
    render_id: Uuid,
) -> ApiResult<PreviewStatus> {
    let states = render_states().lock()
        .map_err(|e| api_err!("internal_error", format!("render states lock poisoned: {e}")))?;
    states.get(&render_id)
        .cloned()
        .ok_or_else(|| api_err!("render_not_found", format!("render {} not found", render_id)))
}

#[tauri::command]
pub async fn preview_cancel(
    render_id: Uuid,
) -> ApiResult<()> {
    let mut states = render_states().lock()
        .map_err(|e| api_err!("internal_error", format!("render states lock poisoned: {e}")))?;
    if let Some(_status) = states.get_mut(&render_id) {
        states.remove(&render_id);
        Ok(())
    } else {
        Err(api_err!("render_not_found", format!("render {} not found", render_id)))
    }
}
