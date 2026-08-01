use crate::api_err;
use crate::commands::pipeline::render_pipeline_for_file;
use crate::error::ApiResult;
use crate::events::AppEvent;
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
    // 校验文件存在（现有逻辑保留）
    let file_path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path
            .clone()
    };
    // 校验 active_pipeline 非空 → graph_empty
    {
        let state = wrapper.0.state.read();
        let pipeline = state
            .active_pipeline
            .as_ref()
            .ok_or_else(|| api_err!("graph_empty", "no active pipeline to render"))?;
        if pipeline.nodes.is_empty() {
            return Err(api_err!("graph_empty", "pipeline graph is empty"));
        }
    }

    let render_id = Uuid::new_v4();
    {
        let mut states = render_states().lock().map_err(|e| {
            api_err!(
                "internal_error",
                format!("render states lock poisoned: {e}")
            )
        })?;
        states.insert(
            render_id,
            PreviewStatus {
                state: "rendering".into(),
                progress: Some(0.0),
                image_id: None,
                error: None,
            },
        );
    }
    // 与 pipeline_execute 对齐：渲染启动即置 pipeline_state 为 running
    // （pipeline_status 在预览期间报告真实状态，而非 idle）。
    {
        let mut ps = wrapper.0.pipeline_state.write();
        ps.state = "running".into();
        ps.execution_id = Some(render_id);
        ps.started_at = Some(crate::commands::pipeline::now_ms());
        ps.error_summary = None;
    }

    let _ = app.emit(
        "app_event",
        AppEvent::PreviewUpdated {
            node_id: Uuid::nil(),
            image_id: file_id,
            status: "recomputing".into(),
            image_url: None,
        },
    );

    // 与 pipeline_execute 相同的真实执行路径（共享辅助函数）
    let handle = wrapper.0.clone();
    let rid = render_id;
    tokio::spawn(async move {
        let result =
            render_pipeline_for_file(handle.clone(), app.clone(), file_id, file_path, rid).await;
        match result {
            Ok((_eid, path)) => {
                if let Ok(mut states) = render_states().lock() {
                    if let Some(status) = states.get_mut(&rid) {
                        status.state = "done".into();
                        status.progress = Some(1.0);
                        status.image_id = Some(file_id);
                    }
                    states.remove(&rid); // Clean up after reading
                }
                // 全局 pipeline 状态同步（pipeline_status 报告真实状态）
                let mut ps = handle.pipeline_state.write();
                ps.state = "done".into();
                ps.finished_at = Some(crate::commands::pipeline::now_ms());
                let _ = app.emit(
                    "app_event",
                    AppEvent::PreviewUpdated {
                        node_id: Uuid::nil(),
                        image_id: file_id,
                        status: "ok".into(),
                        image_url: Some(path),
                    },
                );
            }
            Err(e) => {
                if let Ok(mut states) = render_states().lock() {
                    if let Some(status) = states.get_mut(&rid) {
                        status.state = "error".into();
                        status.error = Some(e.message.clone());
                    }
                }
                let mut ps = handle.pipeline_state.write();
                ps.state = "error".into();
                ps.finished_at = Some(crate::commands::pipeline::now_ms());
                ps.error_summary = Some(e.message.clone());
                let _ = app.emit(
                    "app_event",
                    AppEvent::PreviewUpdated {
                        node_id: Uuid::nil(),
                        image_id: file_id,
                        status: "error".into(),
                        image_url: None,
                    },
                );
            }
        }
    });

    Ok(render_id)
}

#[tauri::command]
pub async fn preview_status(render_id: Uuid) -> ApiResult<PreviewStatus> {
    let states = render_states().lock().map_err(|e| {
        api_err!(
            "internal_error",
            format!("render states lock poisoned: {e}")
        )
    })?;
    states.get(&render_id).cloned().ok_or_else(|| {
        api_err!(
            "render_not_found",
            format!("render {} not found", render_id)
        )
    })
}

#[tauri::command]
pub async fn preview_cancel(render_id: Uuid) -> ApiResult<()> {
    let mut states = render_states().lock().map_err(|e| {
        api_err!(
            "internal_error",
            format!("render states lock poisoned: {e}")
        )
    })?;
    if let Some(_status) = states.get_mut(&render_id) {
        states.remove(&render_id);
        Ok(())
    } else {
        Err(api_err!(
            "render_not_found",
            format!("render {} not found", render_id)
        ))
    }
}
