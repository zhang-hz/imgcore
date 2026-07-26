use crate::error::ApiResult;
use crate::state::AppStateWrapper;
use imgcore_state::Preset;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

#[derive(Serialize)]
pub struct PresetSummary {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: i64,
    pub modified_at: i64,
    pub node_count: u32,
}

#[tauri::command]
pub async fn presets_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<PresetSummary>> {
    let state = wrapper.0.state.read();
    Ok(state
        .presets
        .iter()
        .map(|p| PresetSummary {
            id: p.id,
            name: p.name.clone(),
            description: if p.metadata.description.is_empty() {
                None
            } else {
                Some(p.metadata.description.clone())
            },
            created_at: p.metadata.created_at,
            modified_at: p.metadata.updated_at,
            node_count: p.graph.nodes.len() as u32,
        })
        .collect())
}

#[tauri::command]
pub async fn presets_get(
    preset_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Preset> {
    let state = wrapper.0.state.read();
    state
        .presets
        .iter()
        .find(|p| p.id == preset_id)
        .cloned()
        .ok_or_else(|| {
            crate::api_err!("preset_not_found", format!("preset {} not found", preset_id))
        })
}

#[tauri::command]
pub async fn presets_save(
    preset: Preset,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let mut state = wrapper.0.state.write();
    if let Some(p) = state.presets.iter_mut().find(|p| p.id == preset.id) {
        *p = preset;
    } else {
        state.presets.push(preset);
    }
    Ok(())
}
