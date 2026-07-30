# 参数声明与 Schema 定义

## 概述

imgcore 使用 JSON Schema（draft-07）作为算子参数的声明式描述语言。每个算子通过一个 JSON Schema 对象定义其所有可调参数的类型、范围、默认值和约束条件。前端根据 Schema 自动生成对应的 UI 控件，无需为每个算子手写参数面板。

这种声明式参数系统带来以下优势：

| 优势 | 说明 |
|------|------|
| **前后端解耦** | 算子只需声明"有什么参数"，前端自动推导"如何展示" |
| **类型安全** | 参数在 Rust 侧通过 jsonschema crate 校验，确保数据有效性 |
| **自文档** | Schema 中的 `description` 字段直接作为 UI 工具提示 |
| **可扩展** | 自定义 Widget 系统覆盖标准 JSON Schema 无法表达的控件 |
| **条件逻辑** | 参数可见性可以根据其他参数的值动态变化 |

---

## JSON Schema 基础

### 标准 Schema 字段

每个算子参数使用 JSON Schema 的 `properties` 关键字定义：

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Exposure",
  "description": "曝光调整算子",
  "type": "object",
  "properties": {
    "ev": {
      "type": "number",
      "title": "曝光补偿",
      "description": "以 EV 为单位的曝光调整值",
      "minimum": -10.0,
      "maximum": 10.0,
      "default": 0.0
    },
    "mode": {
      "type": "string",
      "title": "模式",
      "description": "曝光调整模式",
      "enum": ["global", "highlight", "shadow"],
      "default": "global"
    }
  },
  "required": ["ev"]
}
```

### Schema 顶层字段

| 字段 | 类型 | 必须 | 说明 |
|------|------|------|------|
| `$schema` | string | 是 | Schema 版本标识，固定为 `"http://json-schema.org/draft-07/schema#"` |
| `title` | string | 否 | 算子显示名称 |
| `description` | string | 否 | 算子详细说明 |
| `type` | string | 是 | 固定为 `"object"` |
| `properties` | object | 是 | 参数定义 |
| `required` | string[] | 否 | 必需参数列表 |
| `allOf` / `oneOf` / `anyOf` | array | 否 | 条件逻辑 |

### 属性字段

每个参数在 `properties` 中定义，支持以下字段：

| 字段 | JSON 类型 | 用于 | 说明 |
|------|-----------|------|------|
| `type` | string | 全部 | `"number"` / `"integer"` / `"boolean"` / `"string"` / `"array"` / `"object"` |
| `title` | string | 全部 | UI 标签 |
| `description` | string | 全部 | 工具提示文本 |
| `default` | 任意 | 全部 | 默认值 |
| `minimum` | number | number, integer | 最小值 |
| `maximum` | number | number, integer | 最大值 |
| `exclusiveMinimum` | number | number, integer | 严格最小值（不含该值） |
| `exclusiveMaximum` | number | number, integer | 严格最大值（不含该值） |
| `multipleOf` | number | number, integer | 步长约束 |
| `enum` | array | string | 可选值列表 |
| `minLength` | integer | string | 字符串最小长度 |
| `maxLength` | integer | string | 字符串最大长度 |
| `minItems` | integer | array | 数组最小元素数 |
| `maxItems` | integer | array | 数组最大元素数 |

---

## 14 种 WidgetKind

标准 JSON Schema 的控件映射有限。imgcore 扩展了 `widget` 系统，在 Schema 属性的 `ui_hint` 字段中声明期望的控件类型（WidgetKind）。

```mermaid
flowchart TB
    subgraph Widgets [控件类型体系]
        W1[Slider 滑块] --> Basic[基本数值型]
        W2[Number 数字输入] --> Basic
        W3[Enum 下拉选择] --> Basic
        W4[Bool 开关] --> Basic

        W5[Color 颜色选择器] --> Advanced[高级控件]
        W6[Point 坐标点] --> Advanced
        W7[Size 尺寸] --> Advanced
        W8[Path 路径选择] --> Advanced
        W9[Curve 曲线编辑器] --> Advanced

        W10[MaskHls HLS 蒙版] --> Special[专用控件]
        W11[Lensfun 镜头校正] --> Special
        W12[Rectangle 矩形] --> Special
        W13[Brush 笔刷] --> Special

        W14[Text 文本输入] --> Other[其他]
    end
```

### 控件完整清单

| # | WidgetKind | 对应 JSON Schema type | 说明 |
|---|-----------|----------------------|------|
| 1 | `Slider` | `number` / `integer` | 带滑块的数值输入 |
| 2 | `Number` | `number` / `integer` | 纯数字输入框 |
| 3 | `Enum` | `string` | 下拉选择器 |
| 4 | `Bool` | `boolean` | 开关切换 |
| 5 | `Text` | `string` | 文本输入 |
| 6 | `Color` | `object` | 颜色选择器（返回 RGBA） |
| 7 | `Point` | `object` | 二维坐标点 |
| 8 | `Size` | `object` | 宽度/高度 |
| 9 | `Path` | `string` | 文件或目录路径选择器 |
| 10 | `Curve` | `array` | 色调曲线编辑器 |
| 11 | `MaskHls` | `object` | HLS 颜色蒙版 |
| 12 | `Lensfun` | `object` | 镜头校正参数 |
| 13 | `Rectangle` | `object` | 矩形区域选择 |
| 14 | `Brush` | `object` | 笔刷参数 |

### 1. Slider（滑块）

带滑动条和数字输入框的组合控件。

```json
{
  "ev": {
    "type": "number",
    "title": "曝光补偿",
    "minimum": -5.0,
    "maximum": 5.0,
    "default": 0.0,
    "ui_hint": {
      "widget": "slider",
      "step": 0.1,
      "unit": "EV"
    }
  }
}
```

| ui_hint 字段 | 类型 | 说明 |
|-------------|------|------|
| `widget` | string | `"slider"` |
| `step` | number | 步进值 |
| `unit` | string | 单位符号 |
| `slider_ticks` | array | 刻度标记位置 |
| `slider_labels` | array | 刻度标签 |

### 2. Number（数字输入）

纯数字输入框，适合无范围限制或范围很大的数值。

```json
{
  "brightness": {
    "type": "number",
    "title": "亮度",
    "default": 0.0,
    "ui_hint": {
      "widget": "number",
      "step": 1,
      "unit": "cd/m²"
    }
  }
}
```

### 3. Enum（下拉选择）

枚举选择器，适用于选择有限的选项。

```json
{
  "blend_mode": {
    "type": "string",
    "title": "混合模式",
    "enum": ["normal", "multiply", "screen", "overlay", "soft_light"],
    "enumLabels": ["正常", "正片叠底", "滤色", "叠加", "柔光"],
    "default": "normal",
    "ui_hint": {
      "widget": "enum",
      "icons": ["Normal", "Multiply", "Screen", "Overlay", "SoftLight"]
    }
  }
}
```

| 扩展字段 | 类型 | 说明 |
|---------|------|------|
| `enumLabels` | string[] | 显示标签（不提供时显示枚举值本身） |
| `ui_hint.icons` | string[] | 可选的图标名称 |

### 4. Bool（开关）

布尔值开关。

```json
{
  "enabled": {
    "type": "boolean",
    "title": "启用",
    "default": true,
    "ui_hint": {
      "widget": "bool"
    }
  }
}
```

### 5. Text（文本输入）

字符串输入框。

```json
{
  "label": {
    "type": "string",
    "title": "文本标签",
    "default": "",
    "maxLength": 256,
    "ui_hint": {
      "widget": "text",
      "multiline": false,
      "placeholder": "输入水印文字"
    }
  }
}
```

### 6. Color（颜色选择器）

颜色拾取器，返回 RGBA 值。

```json
{
  "tint_color": {
    "type": "object",
    "title": "色调颜色",
    "properties": {
      "r": { "type": "number", "minimum": 0, "maximum": 255 },
      "g": { "type": "number", "minimum": 0, "maximum": 255 },
      "b": { "type": "number", "minimum": 0, "maximum": 255 },
      "a": { "type": "number", "minimum": 0, "maximum": 255 }
    },
    "default": { "r": 255, "g": 255, "b": 255, "a": 255 },
    "ui_hint": {
      "widget": "color",
      "format": "rgba",
      "show_alpha": true,
      "swatches": [
        { "r": 255, "g": 0, "b": 0 },
        { "r": 0, "g": 255, "b": 0 },
        { "r": 0, "g": 0, "b": 255 }
      ]
    }
  }
}
```

### 7. Point（坐标点）

二维坐标输入。

```json
{
  "center": {
    "type": "object",
    "title": "中心点",
    "properties": {
      "x": { "type": "number", "description": "X 坐标" },
      "y": { "type": "number", "description": "Y 坐标" }
    },
    "default": { "x": 0.5, "y": 0.5 },
    "ui_hint": {
      "widget": "point",
      "unit": "normalized",
      "show_preview": true
    }
  }
}
```

### 8. Size（尺寸）

宽度/高度输入对。

```json
{
  "output_size": {
    "type": "object",
    "title": "输出尺寸",
    "properties": {
      "width": { "type": "integer", "minimum": 1 },
      "height": { "type": "integer", "minimum": 1 }
    },
    "default": { "width": 1920, "height": 1080 },
    "ui_hint": {
      "widget": "size",
      "lock_aspect": true,
      "aspect_ratio": 1.777
    }
  }
}
```

### 9. Path（路径选择）

文件系统路径选择器。

```json
{
  "output_path": {
    "type": "string",
    "title": "输出路径",
    "default": "",
    "ui_hint": {
      "widget": "path",
      "path_type": "file",
      "filters": [
        { "name": "JPEG 图片", "patterns": ["*.jpg", "*.jpeg"] },
        { "name": "PNG 图片", "patterns": ["*.png"] }
      ],
      "must_exist": false
    }
  }
}
```

| ui_hint 字段 | 类型 | 可选值 |
|-------------|------|--------|
| `path_type` | string | `"file"` / `"directory"` / `"save"` |
| `filters` | array | 文件类型过滤器 |
| `must_exist` | boolean | 路径必须存在 |

### 10. Curve（曲线编辑器）

色调曲线编辑器，支持多通道独立编辑。

```json
{
  "tone_curve": {
    "type": "object",
    "title": "色调曲线",
    "properties": {
      "curve_r": {
        "type": "array",
        "items": { "type": "array", "minItems": 2, "maxItems": 2 },
        "description": "红色通道曲线控制点"
      },
      "curve_g": {
        "type": "array",
        "items": { "type": "array", "minItems": 2, "maxItems": 2 },
        "description": "绿色通道曲线控制点"
      },
      "curve_b": {
        "type": "array",
        "items": { "type": "array", "minItems": 2, "maxItems": 2 },
        "description": "蓝色通道曲线控制点"
      }
    },
    "ui_hint": {
      "widget": "curve",
      "channels": ["r", "g", "b", "luminance"],
      "default_channel": "luminance",
      "x_label": "输入",
      "y_label": "输出",
      "grid_lines": 10,
      "max_points": 64,
      "histogram_overlay": true
    }
  }
}
```

曲线编辑器内部数据结构：

```typescript
// 前端 TypeScript 类型
interface CurveChannel {
  points: [number, number][];  // [[x0, y0], [x1, y1], ...]
  interpolation: 'linear' | 'cubic' | 'catmull-rom';
}

interface CurveData {
  curve_r: CurveChannel;
  curve_g: CurveChannel;
  curve_b: CurveChannel;
  master?: CurveChannel;  // 主通道（同时影响所有通道）
}
```

### 11. MaskHls（HLS 蒙版）

HLS（色相/亮度/饱和度）颜色范围蒙版——用于按颜色选择区域。

```json
{
  "color_mask": {
    "type": "object",
    "title": "颜色蒙版",
    "properties": {
      "hue_min": { "type": "number", "minimum": 0, "maximum": 360 },
      "hue_max": { "type": "number", "minimum": 0, "maximum": 360 },
      "lightness_min": { "type": "number", "minimum": 0, "maximum": 1 },
      "lightness_max": { "type": "number", "minimum": 0, "maximum": 1 },
      "saturation_min": { "type": "number", "minimum": 0, "maximum": 1 },
      "saturation_max": { "type": "number", "minimum": 0, "maximum": 1 },
      "feather": { "type": "number", "minimum": 0, "maximum": 1 }
    },
    "default": {
      "hue_min": 0, "hue_max": 360,
      "lightness_min": 0, "lightness_max": 1,
      "saturation_min": 0, "saturation_max": 1,
      "feather": 0.1
    },
    "ui_hint": {
      "widget": "mask_hls",
      "show_color_wheel": true,
      "show_preview": "mask_overlay"
    }
  }
}
```

### 12. Lensfun（镜头校正）

镜头畸变校正参数，基于 Lensfun 数据库。

```json
{
  "lens_correction": {
    "type": "object",
    "title": "镜头校正",
    "properties": {
      "make": { "type": "string", "title": "相机厂商" },
      "model": { "type": "string", "title": "相机型号" },
      "lens": { "type": "string", "title": "镜头型号" },
      "focal_length": { "type": "number", "title": "焦距 (mm)" },
      "aperture": { "type": "number", "title": "光圈" },
      "distance": { "type": "number", "title": "对焦距离 (m)" },
      "correct_distortion": { "type": "boolean", "default": true },
      "correct_vignetting": { "type": "boolean", "default": true },
      "correct_tca": { "type": "boolean", "default": true }
    },
    "ui_hint": {
      "widget": "lensfun",
      "auto_detect": true
    }
  }
}
```

### 13. Rectangle（矩形）

矩形区域选择——用于裁剪、局部调整等。

```json
{
  "crop_rect": {
    "type": "object",
    "title": "裁剪区域",
    "properties": {
      "x": { "type": "number", "description": "左上角 X" },
      "y": { "type": "number", "description": "左上角 Y" },
      "width": { "type": "number", "description": "宽度" },
      "height": { "type": "number", "description": "高度" },
      "unit": { "type": "string", "enum": ["pixel", "percent"], "default": "percent" }
    },
    "default": { "x": 0, "y": 0, "width": 100, "height": 100, "unit": "percent" },
    "ui_hint": {
      "widget": "rectangle",
      "allow_rotation": false,
      "show_overlay": true,
      "preset_aspect_ratios": [
        { "label": "原始", "ratio": 0 },
        { "label": "1:1", "ratio": 1 },
        { "label": "4:3", "ratio": 1.333 },
        { "label": "16:9", "ratio": 1.777 }
      ]
    }
  }
}
```

### 14. Brush（笔刷）

局部调整笔刷参数——用于选择性编辑。

```json
{
  "brush": {
    "type": "object",
    "title": "笔刷",
    "properties": {
      "strokes": {
        "type": "array",
        "description": "笔触列表"
      },
      "size": { "type": "number", "minimum": 1, "maximum": 500, "default": 50 },
      "hardness": { "type": "number", "minimum": 0, "maximum": 1, "default": 0.8 },
      "opacity": { "type": "number", "minimum": 0, "maximum": 1, "default": 1.0 },
      "flow": { "type": "number", "minimum": 0, "maximum": 1, "default": 1.0 }
    },
    "ui_hint": {
      "widget": "brush",
      "show_size_preview": true,
      "cursor_icon": "circle"
    }
  }
}
```

---

## `ui_hint` 扩展机制

所有控件类型通过 Schema 中的 `ui_hint` 字段声明。`ui_hint` 是一个 JSON 对象，其中 `widget` 字段指定控件类型，其余字段为控件专属参数。

```typescript
// ui_hint 的 TypeScript 类型定义
interface UiHint {
  widget: WidgetKind;  // 控件类型

  // 通用字段（所有控件可选）
  step?: number;          // 步进值
  unit?: string;          // 单位
  visible?: boolean | string;  // 可见性（布尔值或条件表达式）
  readonly?: boolean;     // 只读
  group?: string;         // 分组名称
  order?: number;         // 显示顺序

  // 控件专属字段（见各控件定义）
  [key: string]: unknown;
}
```

### 自动推导规则

如果未提供 `ui_hint.widget`，前端根据 JSON Schema 的类型自动推导控件：

| Schema type | 附加条件 | 推导的 Widget |
|-------------|---------|--------------|
| `number` | 有 `minimum` + `maximum` | `Slider` |
| `number` | 无范围 | `Number` |
| `integer` | 有范围 | `Slider` |
| `boolean` | - | `Bool` |
| `string` | 有 `enum` | `Enum` |
| `string` | 无 `enum` | `Text` |
| `object` | 有 `properties` | 根据内部类型推导 |

---

## 条件可见性

参数的条件可见性允许根据其他参数的值动态显示或隐藏 UI 控件。

### 基础条件语法

```json
{
  "properties": {
    "mode": {
      "type": "string",
      "title": "模式",
      "enum": ["simple", "advanced"],
      "default": "simple"
    },
    "simple_value": {
      "type": "number",
      "title": "简单值",
      "ui_hint": {
        "visible": {
          "if": { "mode": { "==": "simple" } }
        }
      }
    },
    "advanced_params": {
      "type": "object",
      "title": "高级参数",
      "ui_hint": {
        "visible": {
          "if": { "mode": { "==": "advanced" } }
        }
      }
    }
  }
}
```

### 条件操作符

| 操作符 | 语法 | 说明 |
|--------|------|------|
| `==` | `{ "field": { "==": value } }` | 等于 |
| `!=` | `{ "field": { "!=": value } }` | 不等于 |
| `>` | `{ "field": { ">": value } }` | 大于 |
| `>=` | `{ "field": { ">=": value } }` | 大于等于 |
| `<` | `{ "field": { "<": value } }` | 小于 |
| `<=` | `{ "field": { "<=": value } }` | 小于等于 |
| `in` | `{ "field": { "in": [a, b] } }` | 在列表中 |
| `and` | `{ "and": [cond1, cond2] }` | 逻辑与 |
| `or` | `{ "or": [cond1, cond2] }` | 逻辑或 |
| `not` | `{ "not": cond }` | 逻辑非 |

### 复合条件示例

```json
{
  "highlight_recovery": {
    "type": "number",
    "title": "高光恢复",
    "minimum": 0,
    "maximum": 100,
    "default": 0,
    "ui_hint": {
      "visible": {
        "and": [
          { "mode": { "==": "advanced" } },
          { "exposure_mode": { "!=": "auto" } },
          { "highlight_warning": { "==": true } }
        ]
      }
    }
  }
}
```

### 条件可见性实现流程

```mermaid
flowchart LR
    A[参数值变更] --> B[触发条件求值]
    B --> C[遍历所有条件参数]
    C --> D{条件满足?}
    D -->|是| E[显示参数控件]
    D -->|否| F[隐藏参数控件]
    E --> G[更新 UI 布局]
    F --> G

    subgraph 求值引擎
        H[解析条件表达式] --> I[获取依赖参数当前值]
        I --> J[执行比较操作符]
        J --> K[组合逻辑操作符]
    end

    B --> H
```

---

## 参数分组与布局

### 分组

使用 `group` 字段将相关参数分组：

```json
{
  "properties": {
    "ev": {
      "type": "number",
      "title": "曝光补偿",
      "ui_hint": { "group": "基本调整", "order": 1 }
    },
    "contrast": {
      "type": "number",
      "title": "对比度",
      "ui_hint": { "group": "基本调整", "order": 2 }
    },
    "shadows": {
      "type": "number",
      "title": "阴影",
      "ui_hint": { "group": "色调调整", "order": 1 }
    },
    "highlights": {
      "type": "number",
      "title": "高光",
      "ui_hint": { "group": "色调调整", "order": 2 }
    }
  }
}
```

### 分组渲染

```mermaid
flowchart TB
    subgraph UI [参数面板渲染]
        P1[--- 基本调整 ---]
        P1A["曝光补偿 [===O===] 0.0 EV"]
        P1B["对比度 [===O===] 0.0"]
        P2[--- 色调调整 ---]
        P2A["阴影 [===O===] 0.0"]
        P2B["高光 [===O===] 0.0"]
    end
```

### 子对象嵌套

复杂参数可以使用嵌套的 `properties` 组织：

```json
{
  "properties": {
    "advanced": {
      "type": "object",
      "title": "高级设置",
      "properties": {
        "noise_reduction": {
          "type": "object",
          "title": "降噪",
          "properties": {
            "luminance": { "type": "number", "title": "亮度降噪", "minimum": 0, "maximum": 100 },
            "color": { "type": "number", "title": "色彩降噪", "minimum": 0, "maximum": 100 }
          }
        }
      },
      "ui_hint": {
        "collapsible": true,
        "collapsed": true
      }
    }
  }
}
```

---

## 自定义 Widget 接口

对于前端无法自动处理的控件类型，imgcore 提供 `CustomWidget` trait 让插件可以自定义渲染：

```rust
// imgcore-schema/src/widgets.rs
pub trait CustomWidget: Send + Sync {
    /// 返回控件类型标识
    fn kind(&self) -> WidgetKind;

    /// 渲染控件（返回前端可消费的渲染指令）
    fn render(&self, ctx: &WidgetContext) -> Result<WidgetHandle, WidgetError>;
}

#[derive(Clone, Debug)]
pub struct WidgetContext {
    /// 当前参数值
    pub current_value: serde_json::Value,
    /// 前端画布上下文
    pub canvas: Option<CanvasInfo>,
    /// 宿主主题信息
    pub theme: ThemeInfo,
}

#[derive(Clone, Debug)]
pub struct WidgetHandle {
    /// HTML/Canvas 渲染指令
    pub render_commands: Vec<RenderCommand>,
    /// 输出值类型
    pub output_schema: serde_json::Value,
}
```

### 注册自定义 Widget

```rust
use imgcore_schema::{CustomWidget, WidgetKind, WidgetContext, WidgetHandle};

struct HistogramWidget;

impl CustomWidget for HistogramWidget {
    fn kind(&self) -> WidgetKind {
        WidgetKind::Curve  // 复用 Curve 控件类型
    }

    fn render(&self, ctx: &WidgetContext) -> Result<WidgetHandle, WidgetError> {
        // 生成直方图渲染指令
        Ok(WidgetHandle {
            render_commands: vec![],
            output_schema: serde_json::json!({}),
        })
    }
}
```

---

## Schema 校验流程

```mermaid
sequenceDiagram
    participant UI as 前端 UI
    participant Store as Zustand Store
    participant Rust as Rust 后端
    participant Schema as Schema 引擎
    participant Op as 算子

    UI->>Store: 用户调整参数
    Store->>Rust: Tauri invoke("set_params")
    Rust->>Op: set_params(new_params)
    Op->>Schema: validate(schema, params)
    Schema-->>Op: Ok / Err

    alt 校验通过
        Op->>Op: 更新内部 params
        Op-->>Rust: Ok(())
        Rust-->>Store: 成功
        Store->>DAG: 触发重算
        DAG->>Preview: 更新预览
    else 校验失败
        Op-->>Rust: Err(SchemaError)
        Rust-->>Store: 错误信息
        Store->>UI: 显示校验错误
    end
```

### 在 Rust 中校验参数

```rust
// imgcore-schema/src/validate.rs
pub fn validate(schema: &Value, value: &Value) -> Result<(), SchemaError> {
    let compiled = JSONSchema::options()
        .with_draft(jsonschema::Draft::Draft7)
        .compile(schema)
        .map_err(|e| SchemaError::Compile(e.to_string()))?;

    let result = compiled.validate(value);
    if let Some(errors) = result.map_err(|e| SchemaError::Validate(e.to_string()))? {
        // 返回第一个错误
        for error in errors {
            return Err(SchemaError::Validate(format!(
                "{} at {}",
                error, error.instance_path
            )));
        }
    }

    Ok(())
}
```

### Schema 生成

使用 `schemars` crate 可以从 Rust 结构体自动生成 JSON Schema：

```rust
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct VignetteParams {
    /// 暗角强度 (0 到 1)
    #[schemars(range(min = 0.0, max = 1.0))]
    pub strength: f64,

    /// 暗角半径 (0 到 1)
    #[schemars(range(min = 0.0, max = 1.0))]
    pub radius: f64,

    /// 羽化
    #[schemars(range(min = 0.0, max = 1.0))]
    pub feather: f64,

    /// 衰减函数类型
    pub falloff: FalloffType,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FalloffType {
    Linear,
    Quadratic,
    Gaussian,
}

// 生成 Schema
let schema = imgcore_schema::generate::<VignetteParams>();
```

---

## Schema 最佳实践

### 1. 始终提供 `default` 值

```json
// 推荐
{
  "ev": {
    "type": "number",
    "default": 0.0,
    "title": "曝光补偿"
  }
}

// 不推荐
{
  "ev": {
    "type": "number",
    "title": "曝光补偿"
    // 无默认值
  }
}
```

默认值确保 DAG 引擎在无用户干预的情况下也能正常运行。

### 2. 提供有意义的 `title` 和 `description`

```json
{
  "temp": {
    "type": "number",
    "title": "色温",
    "description": "白平衡色温调整，单位开尔文 (K)。范围 2000K（暖）到 10000K（冷）",
    "minimum": 2000,
    "maximum": 10000,
    "default": 5500
  }
}
```

`title` 作为 UI 标签，`description` 自动成为工具提示文本。

### 3. 合理使用范围约束

```json
// 有物理限制时务必声明范围
"contrast": {
  "type": "number",
  "minimum": -100,
  "maximum": 100,
  "default": 0
}
```

### 4. 条件可见性不要过度嵌套

复杂的条件树会降低 UI 响应速度。推荐最多三层条件嵌套。

### 5. 避免过大的 Schema

单个算子的 Schema 不应超过 50 个参数。如果算子需要大量参数，考虑拆分为多个子算子。

### 6. 使用 `group` 组织相关参数

将参数按功能分组可以大幅提升可用性。建议每组不超过 8 个参数。

---

## 完整示例：高级暗角算子 Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "高级暗角",
  "description": "可控制形状、颜色和混合模式的暗角效果",
  "type": "object",
  "properties": {
    "strength": {
      "type": "number",
      "title": "强度",
      "minimum": 0.0,
      "maximum": 1.0,
      "default": 0.5,
      "ui_hint": { "widget": "slider", "step": 0.01, "group": "基本" }
    },
    "shape": {
      "type": "string",
      "title": "形状",
      "enum": ["circular", "elliptical", "rectangular"],
      "enumLabels": ["圆形", "椭圆形", "矩形"],
      "default": "circular",
      "ui_hint": { "widget": "enum", "group": "基本" }
    },
    "radius": {
      "type": "number",
      "title": "半径",
      "minimum": 0.0,
      "maximum": 1.0,
      "default": 0.75,
      "ui_hint": { "widget": "slider", "step": 0.01, "group": "基本" }
    },
    "feather": {
      "type": "number",
      "title": "羽化",
      "minimum": 0.0,
      "maximum": 1.0,
      "default": 0.3,
      "ui_hint": { "widget": "slider", "step": 0.01, "group": "基本" }
    },
    "falloff": {
      "type": "string",
      "title": "衰减",
      "enum": ["linear", "quadratic", "gaussian"],
      "enumLabels": ["线性", "二次", "高斯"],
      "default": "linear",
      "ui_hint": { "widget": "enum", "group": "基本" }
    },
    "aspect_ratio": {
      "type": "number",
      "title": "纵横比",
      "minimum": 0.1,
      "maximum": 10.0,
      "default": 1.0,
      "ui_hint": {
        "widget": "number",
        "group": "形状",
        "visible": { "shape": { "==": "elliptical" } }
      }
    },
    "use_tint": {
      "type": "boolean",
      "title": "使用色调",
      "default": false,
      "ui_hint": { "widget": "bool", "group": "颜色" }
    },
    "tint_color": {
      "type": "object",
      "title": "色调颜色",
      "properties": {
        "r": { "type": "number", "minimum": 0, "maximum": 255, "default": 0 },
        "g": { "type": "number", "minimum": 0, "maximum": 255, "default": 0 },
        "b": { "type": "number", "minimum": 0, "maximum": 255, "default": 0 }
      },
      "ui_hint": {
        "widget": "color",
        "group": "颜色",
        "visible": { "use_tint": { "==": true } }
      }
    },
    "blend_mode": {
      "type": "string",
      "title": "混合模式",
      "enum": ["multiply", "screen", "overlay", "soft_light", "color_burn"],
      "enumLabels": ["正片叠底", "滤色", "叠加", "柔光", "颜色加深"],
      "default": "multiply",
      "ui_hint": {
        "widget": "enum",
        "group": "高级",
        "visible": { "use_tint": { "==": true } }
      }
    },
    "highlight_protection": {
      "type": "number",
      "title": "高光保护",
      "minimum": 0.0,
      "maximum": 1.0,
      "default": 0.0,
      "ui_hint": { "widget": "slider", "step": 0.01, "group": "高级" }
    },
    "center_offset": {
      "type": "object",
      "title": "中心偏移",
      "properties": {
        "x": { "type": "number", "minimum": -1, "maximum": 1, "default": 0 },
        "y": { "type": "number", "minimum": -1, "maximum": 1, "default": 0 }
      },
      "ui_hint": { "widget": "point", "group": "形状" }
    }
  },
  "required": ["strength", "radius"]
}
```

生成的 UI 布局：

```
┌─ 基本 ──────────────────────────┐
│ 强度              [===O===] 0.50 │
│ 形状              [ circular ▼ ] │
│ 半径              [===O===] 0.75 │
│ 羽化              [===O===] 0.30 │
│ 衰减              [ linear ▼  ]  │
├─ 形状 ──────────────────────────┤
│ 纵横比               [  1.0  ]   │  ← 仅 shape=elliptical 时显示
│ 中心偏移               [∘]       │
├─ 颜色 ──────────────────────────┤
│ ☑ 使用色调                      │
│ 色调颜色            [■]          │  ← 仅 use_tint=true 时显示
├─ 高级 ──────────────────────────┤
│ 混合模式          [ multiply ▼ ] │  ← 仅 use_tint=true 时显示
│ 高光保护          [===O===] 0.0  │
└──────────────────────────────────┘
```

---

## 总结

imgcore 的参数声明系统基于 JSON Schema draft-07，通过 14 种 WidgetKind 覆盖从简单滑块到复杂曲线编辑器的全部 UI 需求。`ui_hint` 扩展机制让每个参数可以精确控制其前端表现，条件可见性系统确保 UI 简洁且上下文相关。

| 知识点 | 关键要点 |
|--------|---------|
| Schema 格式 | JSON Schema draft-07, `type: object`, `properties` 定义参数 |
| WidgetKind | 14 种控件，通过 `ui_hint.widget` 声明 |
| 自动推导 | 未指定 widget 时，根据 JSON type + 约束自动选择 |
| 条件可见性 | `ui_hint.visible` 支持关系操作符和逻辑组合 |
| 分组布局 | `ui_hint.group` 组织参数，`order` 控制排序 |
| 自定义 Widget | 通过 `CustomWidget` trait 扩展新控件类型 |
| 校验 | 运行时使用 jsonschema crate 验证参数值 |
