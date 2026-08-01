// crates/imgcore-tui/src/commands/operators/mod_utils.rs（新文件，mod.rs 声明 `mod mod_utils; pub use mod_utils::*;`）
//! JSON Schema → 前端 OperatorSchema 转换器（widget 推断规则集中在此）
use imgcore_ops_sdk::OpCategory;
use serde::Serialize;
use serde_json::Value;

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
    pub widget: String, // "Slider" | "Number" | "Bool" | "Enum" | "Text" | "Curve"
    pub default: Value,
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

/// JSON Schema properties → ParamDef（widget 推断规则）：
///   - boolean  → Bool
///   - string + enum → Enum（enum_values = enum；labels 缺省同值）
///   - array → Curve（点数组，如 tone_curve 的 curve_r/curve_g/curve_b）
///   - number/integer + format=curve → Curve
///   - number/integer + min/max 均有 → Slider（step 缺省 0.01）
///   - number/integer 其他 → Number
///   - string 其他 → Text
///   - group 缺省 "General"
pub fn schema_to_operator_schema(
    op_id: &str,
    display_name: &str,
    category: &OpCategory,
    schema_json: &Value,
) -> OperatorSchema {
    let (parameters, groups) = parse_properties(schema_json);
    let (inputs, outputs) = default_ports(category);
    OperatorSchema {
        op_id: op_id.into(),
        display_name: display_name.into(),
        description: op_id.into(),
        icon: String::new(),
        color: String::new(),
        tags: vec!["builtin".into()],
        inputs,
        outputs,
        parameters,
        groups,
    }
}

fn parse_properties(schema: &Value) -> (Vec<ParamDef>, Vec<ParamGroupDef>) {
    let mut params = Vec::new();
    let mut group_set: Vec<String> = Vec::new();
    if let Some(props) = schema.get("properties").and_then(|p| p.as_object()) {
        for (key, prop) in props {
            let ptype = prop
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap_or("string");
            let has_enum = prop.get("enum").map(|e| e.is_array()).unwrap_or(false);
            let format = prop.get("format").and_then(|f| f.as_str()).unwrap_or("");
            let has_min = prop.get("minimum").is_some();
            let has_max = prop.get("maximum").is_some();
            let widget = if ptype == "boolean" {
                "Bool"
            } else if has_enum {
                "Enum"
            } else if ptype == "array" || format == "curve" {
                "Curve"
            } else if has_min && has_max {
                "Slider"
            } else if ptype == "number" || ptype == "integer" {
                "Number"
            } else {
                "Text"
            };
            let min = prop.get("minimum").and_then(|v| v.as_f64());
            let max = prop.get("maximum").and_then(|v| v.as_f64());
            let default = prop.get("default").cloned().unwrap_or(Value::Null);
            let enum_values = prop.get("enum").and_then(|e| e.as_array()).map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            });
            let group = "General".to_string();
            if !group_set.contains(&group) {
                group_set.push(group.clone());
            }
            params.push(ParamDef {
                key: key.clone(),
                label: key.clone(),
                description: None,
                widget: widget.into(),
                default,
                min,
                max,
                step: if widget == "Slider" { Some(0.01) } else { None },
                unit: None,
                enum_values,
                enum_labels: None,
                group: group.clone(),
            });
        }
    }
    let groups = group_set
        .into_iter()
        .map(|name| ParamGroupDef {
            name,
            collapsed: false,
        })
        .collect();
    (params, groups)
}

fn default_ports(category: &OpCategory) -> (Vec<PortDef>, Vec<PortDef>) {
    let image = |id: &str, name: &str| PortDef {
        id: id.into(),
        name: name.into(),
        data_type: "image".into(),
        required: true,
    };
    match category {
        OpCategory::Input => (vec![], vec![image("out", "Image Output")]),
        OpCategory::Output => (vec![image("in", "Image Input")], vec![]),
        _ => (
            vec![image("in", "Image Input")],
            vec![image("out", "Image Output")],
        ),
    }
}
