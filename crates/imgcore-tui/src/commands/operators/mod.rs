pub mod operators_data;
pub mod mod_utils;
pub use mod_utils::*;

use operators_data::{OpDescriptor, all_operators};
use crate::error::ApiResult;
use crate::api_err;
use crate::AppStateWrapper;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct OpCategoryDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub count: usize,
}

/// 旧 id → 真实算子 id 的兼容映射（仅 4 个有真实对应的旧 id）。
/// T2a 将收敛为 imgcore_tasks::execution::resolve_op_id，此处为内联临时版本。
fn resolve_op_id_local(id: &str) -> Option<&str> {
    match id {
        "builtin:exposure" => Some("image.exposure"),
        "builtin:tone_curve" => Some("image.tone_curve"),
        "builtin:raw_input" => Some("image.input"),
        "builtin:colorspace" => Some("image.color_space"),
        other if other.starts_with("image.") => Some(other),
        _ => None,
    }
}

#[tauri::command]
pub async fn operators_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<OpDescriptor>> {
    let registry = wrapper.0.op_registry.clone();
    Ok(all_operators(&registry))
}

#[tauri::command]
pub async fn operators_categories(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<OpCategoryDef>> {
    let ops = operators_list(wrapper).await?;
    // 与现有逻辑一致：按 category 聚合 count（OpCategoryDef 结构保留）
    let mut cat_map: std::collections::HashMap<&str, (String, String, usize)> = std::collections::HashMap::new();
    cat_map.insert("Input", ("input".into(), "#ef4444".into(), 0usize));
    cat_map.insert("Output", ("output".into(), "#14b8a6".into(), 0));
    cat_map.insert("Filter", ("filter".into(), "#6366f1".into(), 0));
    cat_map.insert("Transform", ("transform".into(), "#06b6d4".into(), 0));
    cat_map.insert("Geometry", ("geometry".into(), "#f59e0b".into(), 0));
    cat_map.insert("Color", ("color".into(), "#8b5cf6".into(), 0));
    cat_map.insert("Metadata", ("metadata".into(), "#3b82f6".into(), 0));

    for op in &ops {
        if let Some((_, _, count)) = cat_map.get_mut(op.category.as_str()) {
            *count += 1;
        }
    }

    Ok(cat_map.into_iter().map(|(name, (id, color, count))| {
        OpCategoryDef { id, name: name.to_string(), color, count }
    }).collect())
}

#[tauri::command]
pub async fn operators_schema(
    op_id: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<OperatorSchema> {
    let registry = wrapper.0.op_registry.clone();
    // T2a 之前先内联旧别名映射（T2a 完成后替换为 imgcore_tasks::execution::resolve_op_id）
    let resolved = resolve_op_id_local(&op_id);
    let id = match resolved { Some(id) => id, None => &op_id };
    let (op, desc) = match registry.get(id) {
        Some(op) => (op, registry.list().into_iter().find(|d| d.id == *id)),
        None => return Err(api_err!("operator_not_found", format!("operator {op_id} not found"))),
    };
    let desc = desc.ok_or_else(|| api_err!("operator_not_found", format!("operator {op_id} not found")))?;
    let _ = op;
    Ok(schema_to_operator_schema(&desc.id, &desc.display_name, &desc.category, &desc.schema_json))
}
