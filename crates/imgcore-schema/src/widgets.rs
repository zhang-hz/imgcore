use serde::{Deserialize, Serialize};

/// Trait for custom UI widgets that can be rendered by the host application.
pub trait CustomWidget: Send + Sync {
    fn kind(&self) -> WidgetKind;
    fn render(&self, ctx: &WidgetContext) -> Result<WidgetHandle, WidgetError>;
}

/// Enum of all supported widget kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    Slider,
    Number,
    Enum,
    Bool,
    Color,
    Point,
    Size,
    Path,
    Curve,
    MaskHls,
    Lensfun,
    Rectangle,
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
    #[error("render failed: {0}")]
    Render(String),
}
