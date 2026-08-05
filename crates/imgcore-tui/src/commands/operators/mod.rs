pub mod mod_utils;
pub mod operators_data;
pub use mod_utils::*;

use crate::api_err;
use crate::error::ApiResult;
use crate::AppStateWrapper;
use operators_data::{all_operators, OpDescriptor};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct OpCategoryDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub count: usize,
}

#[tauri::command]
pub async fn operators_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<OpDescriptor>> {
    let registry = wrapper.0.op_registry.clone();
    Ok(all_operators(&registry))
}

#[tauri::command]
pub async fn operators_categories(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<OpCategoryDef>> {
    let ops = operators_list(wrapper).await?;
    // 与现有逻辑一致：按 category 聚合 count（OpCategoryDef 结构保留）
    let mut cat_map: std::collections::HashMap<&str, (String, String, usize)> =
        std::collections::HashMap::new();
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

    Ok(cat_map
        .into_iter()
        .map(|(name, (id, color, count))| OpCategoryDef {
            id,
            name: name.to_string(),
            color,
            count,
        })
        .collect())
}

#[tauri::command]
pub async fn operators_schema(
    op_id: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<OperatorSchema> {
    let registry = wrapper.0.op_registry.clone();
    // 旧 id 兼容映射收敛至 imgcore_tasks::execution::resolve_op_id（T2a）
    let resolved = imgcore_tasks::execution::resolve_op_id(&op_id);
    let id = match resolved {
        Some(id) => id,
        None => &op_id,
    };
    let (op, desc) = match registry.get(id) {
        Some(op) => (op, registry.list().into_iter().find(|d| d.id == *id)),
        None => {
            return Err(api_err!(
                "operator_not_found",
                format!("operator {op_id} not found")
            ))
        }
    };
    let desc =
        desc.ok_or_else(|| api_err!("operator_not_found", format!("operator {op_id} not found")))?;
    let _ = op;
    // audit F15：schema 端点的 description/icon/color 复用 operators_data 目录
    // 派生文案（describe/icon_for/color_for）——原实现为占位（description=op_id、
    // icon/color 空串），与 operators_list 提供的真实文案脱节。
    let meta = all_operators(&registry).into_iter().find(|d| d.id == *id);
    let mut schema = schema_to_operator_schema(
        &desc.id,
        &desc.display_name,
        &desc.category,
        &desc.schema_json,
    );
    if let Some(meta) = meta {
        apply_operator_meta(&mut schema, &meta);
    }
    Ok(schema)
}
