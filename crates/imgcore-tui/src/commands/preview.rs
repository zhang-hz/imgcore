use crate::api_err;
use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::OnceLock;
use tauri::{Emitter, State};
use uuid::Uuid;

static NEXT_RENDER_ID: AtomicU64 = AtomicU64::new(1);
static RENDER_STATES: OnceLock<std::sync::Mutex<HashMap<Uuid, PreviewStatus>>> = OnceLock::new();

fn render_states() -> &'static std::sync::Mutex<HashMap<Uuid, PreviewStatus>> {
    RENDER_STATES.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

#[derive(Serialize, Clone)]
pub struct PreviewStatus {
    pub state: String,       // "idle" | "rendering" | "done" | "error"
    pub progress: Option<f32>,
    pub image_id: Option<Uuid>,
    pub error: Option<String>,
}

// ===== preview.request =====

#[derive(Deserialize)]
pub struct PreviewRequest {
    pub file_id: Uuid,
    pub pipeline_id: Option<Uuid>,
}

#[tauri::command]
pub async fn preview_request(
    req: PreviewRequest,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let render_id = Uuid::new_v4();

    // Verify file exists
    {
        let state = wrapper.0.state.read();
        state.library.file(req.file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", req.file_id)))?;
    }

    // Set initial status
    {
        let mut states = render_states().lock().unwrap();
        states.insert(render_id, PreviewStatus {
            state: "rendering".into(),
            progress: Some(0.0),
            image_id: None,
            error: None,
        });
    }

    // Emit recomputing event
    let _ = app.emit("app_event", serde_json::json!({
        "kind": "preview_updated",
        "node_id": Uuid::nil(),
        "image_id": req.file_id,
        "status": "recomputing",
        "image_url": null,
    }));

    // Spawn async preview computation
    let app_clone = app.clone();
    let rid = render_id;
    let fid = req.file_id;
    tokio::spawn(async move {
        // TODO: actual DAG execution for preview
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Mark as done
        if let Ok(mut states) = render_states().lock() {
            if let Some(status) = states.get_mut(&rid) {
                status.state = "done".into();
                status.progress = Some(1.0);
                status.image_id = Some(fid);
            }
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

// ===== preview.status =====

#[tauri::command]
pub async fn preview_status(
    render_id: Uuid,
) -> ApiResult<PreviewStatus> {
    let states = render_states().lock().unwrap();
    states.get(&render_id)
        .cloned()
        .ok_or_else(|| api_err!("render_not_found", format!("render {} not found", render_id)))
}

// ===== preview.cancel =====

#[tauri::command]
pub async fn preview_cancel(
    render_id: Uuid,
) -> ApiResult<()> {
    let mut states = render_states().lock().unwrap();
    if let Some(status) = states.get_mut(&render_id) {
        status.state = "idle".into();
        Ok(())
    } else {
        Err(api_err!("render_not_found", format!("render {} not found", render_id)))
    }
}
