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
    /// 原始 JSON Schema 类型名（"integer"|"number"|"boolean"|"string"|"enum"|"array"）。
    /// 审计 F08：widget 名只编码控件形状不编码数值类型，crop 等整数参数
    /// 经 Slider 推断后整数性丢失；前端据此获得整数语义（step=1、i32 映射）。
    /// additive 字段，旧前端忽略，无契约破坏。
    pub value_type: String,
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

/// audit F15：把算子目录元数据（description/icon/color）应用到转换结果。
/// `schema_to_operator_schema` 保持纯转换（description=op_id、icon/color 空串
/// 的占位）；`operators_schema` 命令调用本函数覆写为 operators_data 派生的
/// 真实文案（describe/icon_for/color_for），与 operators_list 保持一致。
pub fn apply_operator_meta(schema: &mut OperatorSchema, meta: &super::operators_data::OpDescriptor) {
    schema.description = meta.description.clone();
    schema.icon = meta.icon.clone();
    schema.color = meta.color.clone();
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
            // value_type 透传原始 JSON Schema type：enum/array 与 widget 推断
            // 对齐（Enum/Curve），其余按 schema 类型名原样发送（审计 F08——
            // 前端据此恢复 crop 等整数参数的整数语义）。
            let value_type = if has_enum {
                "enum".into()
            } else if ptype == "array" || format == "curve" {
                "array".into()
            } else {
                ptype.to_string()
            };
            params.push(ParamDef {
                key: key.clone(),
                label: key.clone(),
                description: None,
                widget: widget.into(),
                value_type,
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

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_ops_sdk::OpCategory;

    fn dummy_schema() -> OperatorSchema {
        schema_to_operator_schema(
            "image.exposure",
            "Exposure",
            &OpCategory::Color,
            &serde_json::json!({}),
        )
    }

    fn dummy_meta() -> super::super::operators_data::OpDescriptor {
        super::super::operators_data::OpDescriptor {
            id: "image.exposure".into(),
            display_name: "Exposure".into(),
            description: "Adjust exposure in EV stops".into(),
            category: "Color".into(),
            icon: "☀️".into(),
            color: "#8b5cf6".into(),
            tags: vec!["builtin".into()],
            version: "0.1.0".into(),
            is_builtin: true,
        }
    }

    /// audit F15：operators_schema 端点经 apply_operator_meta 复用目录真实
    /// 文案——description 不再是 op_id 占位、icon/color 不再是空串。
    #[test]
    fn apply_meta_overrides_placeholder_fields() {
        let mut schema = dummy_schema();
        // 占位状态（修复前契约）：description=op_id、icon/color 空串
        assert_eq!(schema.description, "image.exposure");
        assert!(schema.icon.is_empty());
        assert!(schema.color.is_empty());

        let meta = dummy_meta();
        apply_operator_meta(&mut schema, &meta);
        assert_eq!(schema.description, "Adjust exposure in EV stops");
        assert_eq!(schema.icon, "☀️");
        assert_eq!(schema.color, "#8b5cf6");
    }
}
