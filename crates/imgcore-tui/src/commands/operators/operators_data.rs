// crates/imgcore-tui/src/commands/operators/operators_data.rs（整文件替换）
//! 算子目录：由 imgcore-ops-builtin 的 OpRegistry 派生（唯一真相源）。
use imgcore_ops_sdk::{OpCategory, OpRegistry};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct OpDescriptor {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub category: String, // 前端 OpCategoryKind："Input"/"Filter"/"Transform"/"Geometry"/"Color"/"Metadata"/"Output"
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub version: String,
    pub is_builtin: bool,
}

pub fn all_operators(registry: &OpRegistry) -> Vec<OpDescriptor> {
    registry
        .list()
        .into_iter()
        .map(|d| OpDescriptor {
            id: d.id.clone(),
            display_name: d.display_name.clone(),
            description: describe(&d.id),
            category: match d.category {
                OpCategory::Input => "Input".into(),
                OpCategory::Output => "Output".into(),
                OpCategory::Filter => "Filter".into(),
                OpCategory::Transform => "Transform".into(),
                OpCategory::Geometry => "Geometry".into(),
                OpCategory::Color => "Color".into(),
                OpCategory::Metadata => "Metadata".into(),
            },
            icon: icon_for(&d.id),
            color: color_for(&d.category),
            tags: vec!["builtin".into()],
            version: env!("CARGO_PKG_VERSION").into(),
            is_builtin: true,
        })
        .collect()
}

fn describe(id: &str) -> String {
    // 各算子的描述文案（与 spec §5 id 清单一一对应）
    match id {
        "image.input" => "Load an image from the active file".into(),
        "image.output" => "Save processed image to disk".into(),
        "image.exposure" => "Adjust exposure in EV stops".into(),
        "image.tone_curve" => "Per-channel tone curve adjustment".into(),
        "image.levels" => "Black/white point and gamma levels".into(),
        "image.white_balance" => "White balance temperature/tint".into(),
        "image.contrast" => "Contrast, saturation and vibrance".into(),
        "image.crop_rotate_flip" => "Crop, rotate and flip geometry".into(),
        "image.metadata" => "Read and write EXIF metadata".into(),
        "image.color_space" => "Convert between color spaces".into(),
        _ => "Built-in operator".into(),
    }
}

fn icon_for(id: &str) -> String {
    match id {
        "image.input" => "📥".into(),
        "image.output" => "📤".into(),
        "image.exposure" => "☀️".into(),
        "image.tone_curve" => "📈".into(),
        "image.levels" => "📊".into(),
        "image.white_balance" => "⚖️".into(),
        "image.contrast" => "🎛️".into(),
        "image.crop_rotate_flip" => "✂️".into(),
        "image.metadata" => "🏷️".into(),
        "image.color_space" => "🎨".into(),
        _ => "🔧".into(),
    }
}

fn color_for(cat: &OpCategory) -> String {
    match cat {
        OpCategory::Input => "#ef4444".into(),
        OpCategory::Output => "#14b8a6".into(),
        OpCategory::Filter => "#6366f1".into(),
        OpCategory::Transform => "#06b6d4".into(),
        OpCategory::Geometry => "#f59e0b".into(),
        OpCategory::Color => "#8b5cf6".into(),
        OpCategory::Metadata => "#3b82f6".into(),
    }
}
