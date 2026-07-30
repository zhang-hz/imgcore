# imgcore-schema：Widget 定义、JSON Schema 与序列化

## 概述

`imgcore-schema` 是 PhotoPipeline 的 UI 组件契约层，定义了算子参数与用户界面控件之间的映射关系。该模块的核心是 `WidgetKind` 枚举——共 14 种变体，每种对应一种 UI 控件类型——以及配套的 JSON Schema 生成、序列化契约和 `serde` 集成。

在 PhotoPipeline 的架构中，算子的参数不是硬编码在 UI 代码中的。算子在注册时声明其参数 schema，`schema` 模块负责将这些声明转化为机器可读的 JSON Schema 和 UI 可渲染的 Widget 描述。这使得插件开发者可以定义自定义 UI 控件，而主程序无需修改。

## WidgetKind：14 种 UI 控件类型

`WidgetKind` 枚举定义了算子参数可以映射的所有 UI 控件类型：

```rust
pub enum WidgetKind {
    // ─── 数值输入 ───
    Slider,        // 滑块
    Dial,          // 旋钮
    NumberInput,   // 数字输入框

    // ─── 布尔与选择 ───
    Checkbox,      // 复选框
    Switch,        // 开关
    Select,        // 下拉选择
    RadioGroup,    // 单选按钮组

    // ─── 色彩 ───
    ColorPicker,   // 颜色选择器
    ColorWheel,    // 色轮

    // ─── 图像操作 ───
    CurveEditor,   // 曲线编辑器
    PointSelector, // 点选择器（局部编辑笔刷等）
    HistogramView, // 直方图显示

    // ─── 复合 ───
    Group,         // 控件组（逻辑容器）
    Button,        // 触发按钮
}
```

每种 `WidgetKind` 关联了特定于该控件类型的元数据：

```rust
impl WidgetKind {
    /// 该 Widget 的默认显示名称
    pub fn default_label(&self) -> &'static str;

    /// 该 Widget 是否接受数值输入
    pub fn is_numeric(&self) -> bool;

    /// 该 Widget 是否可用于复合布局
    pub fn is_container(&self) -> bool;
}
```

## Widget 定义

一个完整的 Widget 定义包含了 UI 渲染所需的所有信息：

```rust
pub struct Widget {
    /// Widget 唯一标识（在算子范围内唯一）
    pub id: WidgetId,

    /// 控件类型
    pub kind: WidgetKind,

    /// 显示标签（支持国际化 key）
    pub label: String,

    /// 描述文本（提示/帮助）
    pub description: Option<String>,

    /// 默认值
    pub default: Value,

    /// 验证约束
    pub constraints: WidgetConstraints,

    /// UI 布局提示
    pub layout_hints: LayoutHints,

    /// 条件可见性规则
    pub visibility: Option<VisibilityRule>,

    /// 子 Widget（仅 Group 类型使用）
    pub children: Vec<Widget>,
}
```

### WidgetConstraints

每个 Widget 可以声明其接受的值的约束：

```rust
pub struct WidgetConstraints {
    /// 数值范围
    pub range: Option<RangeConstraint>,
    /// 步进值
    pub step: Option<f64>,
    /// 可选值列表（Select / RadioGroup）
    pub options: Option<Vec<SelectOption>>,
    /// 正则表达式模式（文本输入）
    pub pattern: Option<String>,
    /// 最小/最大长度
    pub length: Option<LengthConstraint>,
    /// 是否必填
    pub required: bool,
}

pub struct RangeConstraint {
    pub min: f64,
    pub max: f64,
    pub exclusive_min: bool,
    pub exclusive_max: bool,
}

pub struct SelectOption {
    pub value: Value,
    pub label: String,
    pub description: Option<String>,
    pub icon: Option<String>,
}
```

### LayoutHints

布局提示指导 UI 如何排列控件：

```rust
pub struct LayoutHints {
    /// 控件宽度策略
    pub width: WidthHint,
    /// 是否占一整行
    pub full_width: bool,
    /// 在 Group 中的顺序
    pub order: u32,
    /// 建议的列数（仅 Group 有效）
    pub columns: Option<u16>,
    /// 控件分组标签
    pub section: Option<String>,
}

pub enum WidthHint {
    Auto,        // 自适应
    Fixed(u16),  // 固定宽度（像素）
    Fill,        // 填充可用空间
    Ratio(f64),  // 占据比例
}
```

### VisibilityRule

条件可见性允许控件根据其他控件的值动态显示/隐藏：

```rust
pub struct VisibilityRule {
    /// 依赖的 Widget ID
    pub depends_on: WidgetId,
    /// 条件
    pub condition: VisibilityCondition,
}

pub enum VisibilityCondition {
    /// 等于某个值
    Equals(Value),
    /// 不等于
    NotEquals(Value),
    /// 数值比较
    GreaterThan(f64),
    LessThan(f64),
    /// 值在集合中
    In(Vec<Value>),
    /// 表达式（运行时求值）
    Expression(String),
}
```

## Value 类型

Widget 的值使用类型安全的 `Value` 枚举：

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Null,
    Bool(bool),
    I64(i64),
    F64(f64),
    String(String),
    Vec(Vec<Value>),
    Map(HashMap<String, Value>),

    // 图像处理特定类型
    Color([f64; 4]),               // RGBA
    Point([f64; 2]),               // (x, y)
    Curve(Vec<ControlPoint>),      // 曲线控制点
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlPoint {
    pub x: f64,
    pub y: f64,
    /// 控制点类型（贝塞尔平滑、线性等）
    pub kind: PointKind,
}

pub enum PointKind {
    Linear,
    Smooth { left_tangent: (f64, f64), right_tangent: (f64, f64) },
    Step,
}
```

## JSON Schema 生成

Widget 定义可以自动推导出对应的 JSON Schema：

```rust
impl Widget {
    /// 从 Widget 定义生成 JSON Schema
    pub fn to_json_schema(&self) -> JsonSchema {
        match self.kind {
            WidgetKind::Slider | WidgetKind::Dial | WidgetKind::NumberInput => {
                self.numeric_schema()
            }
            WidgetKind::Checkbox | WidgetKind::Switch => {
                JsonSchema::Boolean { default: self.default.as_bool() }
            }
            WidgetKind::Select | WidgetKind::RadioGroup => {
                JsonSchema::Enum {
                    options: self.constraints.options
                        .as_ref()
                        .map(|opts| opts.iter().map(|o| self.value_to_schema(&o.value)).collect())
                        .unwrap_or_default(),
                    default: self.default.clone(),
                }
            }
            WidgetKind::ColorPicker | WidgetKind::ColorWheel => {
                JsonSchema::Array {
                    items: Box::new(JsonSchema::Number {
                        range: Some(RangeConstraint { min: 0.0, max: 1.0, exclusive_min: false, exclusive_max: false }),
                        default: None,
                    }),
                    min_length: Some(3),
                    max_length: Some(4),
                    default: Some(self.default.clone()),
                }
            }
            WidgetKind::CurveEditor => {
                JsonSchema::Array {
                    items: Box::new(JsonSchema::Object {
                        properties: vec![
                            ("x".into(), JsonSchema::Number { range: Some(RangeConstraint { min: 0.0, max: 1.0, exclusive_min: false, exclusive_max: false }), default: None }),
                            ("y".into(), JsonSchema::Number { range: Some(RangeConstraint { min: 0.0, max: 1.0, exclusive_min: false, exclusive_max: false }), default: None }),
                        ],
                        required: vec!["x".into(), "y".into()],
                    }),
                    default: Some(self.default.clone()),
                    ..Default::default()
                }
            }
            WidgetKind::Group => {
                JsonSchema::Object {
                    properties: self.children.iter().map(|c| {
                        (c.id.clone(), c.to_json_schema())
                    }).collect(),
                    required: self.children.iter()
                        .filter(|c| c.constraints.required)
                        .map(|c| c.id.clone())
                        .collect(),
                }
            }
            WidgetKind::Button | WidgetKind::PointSelector | WidgetKind::HistogramView => {
                JsonSchema::Null // 这些类型的值不需要验证
            }
        }
    }
}
```

生成的 JSON Schema 示例（用于"亮度/对比度"算子）：

```json
{
  "type": "object",
  "properties": {
    "brightness": {
      "type": "number",
      "minimum": -100,
      "maximum": 100,
      "default": 0,
      "widget": {
        "kind": "slider",
        "label": "亮度",
        "step": 1
      }
    },
    "contrast": {
      "type": "number",
      "minimum": -100,
      "maximum": 100,
      "default": 0,
      "widget": {
        "kind": "slider",
        "label": "对比度",
        "step": 1
      }
    },
    "mode": {
      "type": "string",
      "enum": ["standard", "vivid", "soft"],
      "default": "standard",
      "widget": {
        "kind": "select",
        "label": "模式",
        "options": [
          { "value": "standard", "label": "标准" },
          { "value": "vivid", "label": "鲜艳" },
          { "value": "soft", "label": "柔和" }
        ]
      }
    }
  }
}
```

## serde 集成

### Widget 的序列化

`Widget` 和 `Value` 都派生或实现了 `Serialize`/`Deserialize`：

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    pub id: WidgetId,
    pub kind: WidgetKind,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub default: Value,
    #[serde(default)]
    pub constraints: WidgetConstraints,
    #[serde(default)]
    pub layout_hints: LayoutHints,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<VisibilityRule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Widget>,
}
```

### 自定义反序列化

`WidgetKind` 的反序列化同时接受短名称（如 `"slider"`）和带命名空间的全名（如 `"imgcore:schema/slider"`）：

```rust
impl<'de> Deserialize<'de> for WidgetKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let kind = match s.trim().to_lowercase().as_str() {
            "slider" | "imgcore:schema/slider" => WidgetKind::Slider,
            "dial" | "imgcore:schema/dial" => WidgetKind::Dial,
            "number_input" | "numberinput" | "imgcore:schema/numberinput" => WidgetKind::NumberInput,
            "checkbox" | "imgcore:schema/checkbox" => WidgetKind::Checkbox,
            "switch" | "imgcore:schema/switch" => WidgetKind::Switch,
            "select" | "imgcore:schema/select" => WidgetKind::Select,
            "radio_group" | "radiogroup" | "imgcore:schema/radiogroup" => WidgetKind::RadioGroup,
            "color_picker" | "colorpicker" | "imgcore:schema/colorpicker" => WidgetKind::ColorPicker,
            "color_wheel" | "colorwheel" | "imgcore:schema/colorwheel" => WidgetKind::ColorWheel,
            "curve_editor" | "curveeditor" | "imgcore:schema/curveeditor" => WidgetKind::CurveEditor,
            "point_selector" | "pointselector" | "imgcore:schema/pointselector" => WidgetKind::PointSelector,
            "histogram_view" | "histogramview" | "imgcore:schema/histogramview" => WidgetKind::HistogramView,
            "group" | "imgcore:schema/group" => WidgetKind::Group,
            "button" | "imgcore:schema/button" => WidgetKind::Button,
            _ => return Err(D::Error::unknown_variant(&s, &[
                "slider", "dial", "number_input", "checkbox", "switch",
                "select", "radio_group", "color_picker", "color_wheel",
                "curve_editor", "point_selector", "histogram_view",
                "group", "button"
            ])),
        };
        Ok(kind)
    }
}
```

## 参数校验

运行时，Widget 的约束用于验证用户输入的参数值：

```rust
impl Widget {
    /// 校验值是否满足 Widget 的约束
    pub fn validate(&self, value: &Value) -> Result<(), ValidationError> {
        self.validate_value(value, &self.constraints)
    }

    fn validate_value(&self, value: &Value, constraints: &WidgetConstraints) -> Result<(), ValidationError> {
        match value {
            Value::Null if constraints.required => {
                Err(ValidationError::Required { widget_id: self.id.clone() })
            }
            Value::F64(n) | Value::I64(n) => {
                let n = n.as_f64();
                if let Some(range) = &constraints.range {
                    if n < range.min || (n == range.min && range.exclusive_min) {
                        return Err(ValidationError::OutOfRange { widget_id: self.id.clone(), value: n, min: Some(range.min), max: None });
                    }
                    if n > range.max || (n == range.max && range.exclusive_max) {
                        return Err(ValidationError::OutOfRange { widget_id: self.id.clone(), value: n, min: None, max: Some(range.max) });
                    }
                }
                Ok(())
            }
            Value::String(s) => {
                if let Some(pattern) = &constraints.pattern {
                    let re = regex::Regex::new(pattern).map_err(|_| ValidationError::InvalidRegex)?;
                    if !re.is_match(s) {
                        return Err(ValidationError::PatternMismatch { widget_id: self.id.clone(), value: s.clone(), pattern: pattern.clone() });
                    }
                }
                Ok(())
            }
            Value::Vec(items) => {
                if let Some(options) = &constraints.options {
                    for item in items {
                        if !options.iter().any(|opt| &opt.value == item) {
                            return Err(ValidationError::InvalidOption { widget_id: self.id.clone(), value: item.clone() });
                        }
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
```

## 国际化支持

Widget 的 label 和 description 字段支持国际化 key 格式：

```
"label": "brightness"         // 直接文本（默认英语）
"label": "__tr:ops.label.brightness"  // i18n key（两下划线前缀）
```

当 UI 端检测到 `__tr:` 前缀时，会通过 i18n 系统查找对应语言的翻译。如果翻译不存在，fallback 为 key 的最后一段。

## 扩展机制

插件可以注册自定义的 Widget 类型：

```rust
pub trait CustomWidget: Send + Sync {
    fn kind_name(&self) -> &'static str;
    fn default_label(&self) -> &'static str;
    fn to_json_schema(&self, widget: &Widget) -> JsonSchema;
    fn validate(&self, widget: &Widget, value: &Value) -> Result<(), ValidationError>;
    fn render(&self, widget: &Widget, value: Value, on_change: Box<dyn Fn(Value)>);
}
```

自定义 Widget 通过 `WidgetRegistry` 注册：

```rust
pub struct WidgetRegistry {
    builtin: EnumMap<WidgetKind, WidgetMeta>,
    custom: HashMap<String, Box<dyn CustomWidget>>,
}

impl WidgetRegistry {
    pub fn register_custom(&mut self, name: &str, widget: Box<dyn CustomWidget>);
    pub fn get(&self, kind: &str) -> Option<&dyn CustomWidget>;
}
```

## WidgetKind 各变体详解

| 变体 | 返回的 Value 类型 | 说明 |
|------|-------------------|------|
| `Slider` | F64 | 水平滑块，带可选刻度标记 |
| `Dial` | F64 | 圆形旋钮，适合角度类参数 |
| `NumberInput` | F64 或 I64 | 可直接键入数值，支持单位后缀 |
| `Checkbox` | Bool | 标准复选框 |
| `Switch` | Bool | 拨动开关，触屏友好 |
| `Select` | String | 下拉列表 |
| `RadioGroup` | String | 单选按钮，适合少量选项（<=6） |
| `ColorPicker` | `Vec<f64>` | 带取色器和预览的颜色选择面板 |
| `ColorWheel` | `Vec<f64>` | HSV 色轮选择器 |
| `CurveEditor` | `Vec<ControlPoint>` | 可编辑的贝塞尔曲线控件 |
| `PointSelector` | `Vec<f64>` | 在图像上选择点/区域的交互控件 |
| `HistogramView` | Null | 只读直方图显示（不产生值） |
| `Group` | Map | 逻辑容器，包含子 Widget |
| `Button` | Null | 触发即时动作（如"自动调整"） |

## 与 TUI 的交互

TUI 层（`imgcore-tui`）使用 Widget 定义动态生成界面：

```mermaid
flowchart LR
    subgraph "imgcore-schema"
        W[Widget 定义]
        JS[JSON Schema]
    end

    subgraph "算子注册"
        OP[Operator trait]
        OP -->|"声明参数"| W
    end

    subgraph "UI 消费"
        TUI[imgcore-tui<br/>终端 UI]
        GUI[GTK / 其他 GUI<br/>（未来）]
    end

    W -->|"序列化为 JSON"| JS
    JS -->|"传递"| TUI
    JS -->|"传递"| GUI
    TUI -->|"用户操作 → Value"| OP
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| WidgetKind 枚举 + 实现 | ~300 |
| Widget 结构体 + 实现 | ~400 |
| WidgetConstraints | ~200 |
| LayoutHints / VisibilityRule | ~200 |
| Value / ControlPoint | ~250 |
| JSON Schema 生成 | ~500 |
| serde 集成 | ~300 |
| 参数校验引擎 | ~350 |
| WidgetRegistry + CustomWidget | ~250 |
| 测试 | ~400 |
| **合计** | **~3,150** |
