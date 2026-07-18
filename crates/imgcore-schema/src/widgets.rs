use serde::{Deserialize, Serialize};

/// Trait for custom UI widgets that can be rendered by the host application.
pub trait CustomWidget: Send + Sync {
    /// 返回此小部件的种类标识。
    fn kind(&self) -> WidgetKind;
    /// 在给定上下文中渲染小部件，返回不透明句柄。
    fn render(&self, ctx: &WidgetContext) -> Result<WidgetHandle, WidgetError>;
}

/// Enum of all supported widget kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    /// 滑块控件（连续数值调节）。
    Slider,
    /// 数值输入框。
    Number,
    /// 下拉枚举选择器。
    Enum,
    /// 布尔开关。
    Bool,
    /// 颜色拾取器。
    Color,
    /// 二维点坐标输入。
    Point,
    /// 尺寸（宽高）输入。
    Size,
    /// 文件路径选择器。
    Path,
    /// 色调曲线编辑器。
    Curve,
    /// HSL 蒙版编辑控件。
    MaskHls,
    /// 镜头校正参数控件。
    Lensfun,
    /// 矩形区域选择控件。
    Rectangle,
    /// 笔刷参数控件。
    Brush,
}

/// Context provided to a widget for rendering (canvas data, etc.).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WidgetContext {
    // Placeholder for canvas / interaction data.
}

/// Opaque handle returned by a widget after rendering.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WidgetHandle {
    // Placeholder for render result.
}

/// Error type for widget rendering.
#[derive(Debug, thiserror::Error, Serialize, Deserialize)]
pub enum WidgetError {
    /// 小部件渲染失败。
    #[error("render failed: {0}")]
    Render(String),
}
