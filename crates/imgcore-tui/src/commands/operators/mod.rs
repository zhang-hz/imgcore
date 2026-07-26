pub(crate) mod operators_data;

use operators_data::{OpDescriptor, all_operators};
use crate::error::ApiResult;
use crate::api_err;
use serde::Serialize;

// ---------------------------------------------------------------------------
// Task 3.1: operators.list + operators.categories
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct OpCategoryDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub count: usize,
}

#[tauri::command]
pub async fn operators_list() -> ApiResult<Vec<OpDescriptor>> {
    Ok(all_operators())
}

#[tauri::command]
pub async fn operators_categories() -> ApiResult<Vec<OpCategoryDef>> {
    let ops = all_operators();
    let mut cat_map: std::collections::HashMap<&str, (String, String, usize)> = std::collections::HashMap::new();
    cat_map.insert("Input", ("input".into(), "#ef4444".into(), 0usize));
    cat_map.insert("Transform", ("transform".into(), "#06b6d4".into(), 0));
    cat_map.insert("Color", ("color".into(), "#8b5cf6".into(), 0));
    cat_map.insert("Correct", ("correct".into(), "#6366f1".into(), 0));
    cat_map.insert("Enhance", ("enhance".into(), "#a855f7".into(), 0));
    cat_map.insert("Metadata", ("metadata".into(), "#3b82f6".into(), 0));
    cat_map.insert("Export", ("export".into(), "#14b8a6".into(), 0));

    for op in &ops {
        if let Some((_, _, count)) = cat_map.get_mut(op.category.as_str()) {
            *count += 1;
        }
    }

    Ok(cat_map.into_iter().map(|(name, (id, color, count))| {
        OpCategoryDef {
            id,
            name: name.to_string(),
            color,
            count,
        }
    }).collect())
}

// ---------------------------------------------------------------------------
// Task 3.2: operators.schema
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct OperatorSchema {
    pub op_id: String,
    pub display_name: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub parameters: Vec<ParamDef>,
    pub groups: Vec<ParamGroupDef>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortDef {
    pub id: String,
    pub name: String,
    pub data_type: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParamDef {
    pub key: String,
    pub label: String,
    pub description: Option<String>,
    pub widget: String,
    pub default: serde_json::Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub unit: Option<String>,
    pub enum_values: Option<Vec<String>>,
    pub enum_labels: Option<Vec<String>>,
    pub group: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParamGroupDef {
    pub name: String,
    pub collapsed: bool,
}

#[tauri::command]
pub async fn operators_schema(op_id: String) -> ApiResult<OperatorSchema> {
    match op_id.as_str() {
        "builtin:exposure" => Ok(exposure_schema()),
        "builtin:tone_curve" => Ok(tone_curve_schema()),
        _ => Err(api_err!("operator_not_found", format!("operator {} not found", op_id))),
    }
}

fn exposure_schema() -> OperatorSchema {
    OperatorSchema {
        op_id: "builtin:exposure".into(),
        display_name: "Exposure".into(),
        description: "Adjust overall brightness".into(),
        icon: "\u{2728}".into(),
        color: "#a855f7".into(),
        tags: vec!["basic".into(), "tone".into()],
        inputs: vec![PortDef { id: "input".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        outputs: vec![PortDef { id: "output".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        parameters: vec![
            ParamDef {
                key: "ev".into(),
                label: "Exposure".into(),
                description: Some("Exposure compensation in EV steps".into()),
                widget: "Slider".into(),
                default: serde_json::json!(0.0),
                min: Some(-5.0),
                max: Some(5.0),
                step: Some(0.01),
                unit: Some("EV".into()),
                enum_values: None,
                enum_labels: None,
                group: "Basic".into(),
            },
        ],
        groups: vec![ParamGroupDef { name: "Basic".into(), collapsed: false }],
    }
}

fn tone_curve_schema() -> OperatorSchema {
    OperatorSchema {
        op_id: "builtin:tone_curve".into(),
        display_name: "Tone Curve".into(),
        description: "Adjust tone curve".into(),
        icon: "\u{1f4c8}".into(),
        color: "#06b6d4".into(),
        tags: vec!["tone".into(), "curve".into()],
        inputs: vec![PortDef { id: "input".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        outputs: vec![PortDef { id: "output".into(), name: "Image".into(), data_type: "image".into(), required: true }],
        parameters: vec![
            ParamDef {
                key: "curve".into(),
                label: "Curve".into(),
                description: Some("Tone curve points".into()),
                widget: "Curve".into(),
                default: serde_json::json!([{"x": 0, "y": 0}, {"x": 1, "y": 1}]),
                min: None,
                max: None,
                step: None,
                unit: None,
                enum_values: None,
                enum_labels: None,
                group: "Curve".into(),
            },
            ParamDef {
                key: "mode".into(),
                label: "Mode".into(),
                description: Some("Curve mode".into()),
                widget: "Enum".into(),
                default: serde_json::json!("rgb"),
                min: None,
                max: None,
                step: None,
                unit: None,
                enum_values: Some(vec!["rgb".into(), "luminosity".into(), "individual".into()]),
                enum_labels: Some(vec!["RGB".into(), "Luminosity".into(), "Individual".into()]),
                group: "Curve".into(),
            },
        ],
        groups: vec![ParamGroupDef { name: "Curve".into(), collapsed: false }],
    }
}
