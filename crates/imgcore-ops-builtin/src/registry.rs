//! 全局内置算子注册。

use imgcore_ops_sdk::{BoxedImageOp, OpCategory, OpDescriptor, OpRegistry};

use crate::ops::{
    color_space::ColorSpace, contrast::Contrast, crop_rotate_flip::CropRotateFlip,
    exposure::Exposure, input::ImageInput, levels::Levels, metadata::MetadataNode,
    output::FileOutput, tone_curve::ToneCurve, white_balance::WhiteBalance,
};

/// 将所有 10 个内置算子注册到 `registry` 中。
///
/// 算子 ID 与 pipeline YAML/JSON 中的 `op` 字段匹配:
///
/// | ID                    | 类型             | 类别       |
/// |-----------------------|------------------|------------|
/// | `image.input`         | ImageInput       | Input      |
/// | `image.output`        | FileOutput       | Output     |
/// | `image.exposure`      | Exposure         | Filter     |
/// | `image.tone_curve`    | ToneCurve        | Transform  |
/// | `image.levels`        | Levels           | Transform  |
/// | `image.white_balance` | WhiteBalance     | Color      |
/// | `image.contrast`      | Contrast         | Filter     |
/// | `image.crop_rotate_flip` | CropRotateFlip | Geometry   |
/// | `image.metadata`      | MetadataNode     | Metadata   |
/// | `image.color_space`   | ColorSpace       | Color      |
pub fn register_all(registry: &mut OpRegistry) {
    // --- Input ---
    registry.register(
        Box::new(ImageInput::new("image.input")) as BoxedImageOp,
        OpDescriptor {
            id: "image.input".into(),
            display_name: "Image Input".into(),
            category: OpCategory::Input,
            schema_json: imgcore_schema::input_schema(),
        },
    );

    // --- Output ---
    registry.register(
        Box::new(FileOutput::new("image.output")) as BoxedImageOp,
        OpDescriptor {
            id: "image.output".into(),
            display_name: "File Output".into(),
            category: OpCategory::Output,
            schema_json: imgcore_schema::output_schema(),
        },
    );

    // --- Exposure ---
    registry.register(
        Box::new(Exposure::new("image.exposure")) as BoxedImageOp,
        OpDescriptor {
            id: "image.exposure".into(),
            display_name: "Exposure".into(),
            category: OpCategory::Filter,
            schema_json: imgcore_schema::exposure_schema(),
        },
    );

    // --- Tone Curve ---
    registry.register(
        Box::new(ToneCurve::new("image.tone_curve")) as BoxedImageOp,
        OpDescriptor {
            id: "image.tone_curve".into(),
            display_name: "Tone Curve".into(),
            category: OpCategory::Transform,
            schema_json: imgcore_schema::tone_curve_schema(),
        },
    );

    // --- Levels ---
    registry.register(
        Box::new(Levels::new("image.levels")) as BoxedImageOp,
        OpDescriptor {
            id: "image.levels".into(),
            display_name: "Levels".into(),
            category: OpCategory::Transform,
            schema_json: imgcore_schema::levels_schema(),
        },
    );

    // --- White Balance ---
    registry.register(
        Box::new(WhiteBalance::new("image.white_balance")) as BoxedImageOp,
        OpDescriptor {
            id: "image.white_balance".into(),
            display_name: "White Balance".into(),
            category: OpCategory::Color,
            schema_json: imgcore_schema::white_balance_schema(),
        },
    );

    // --- Contrast ---
    registry.register(
        Box::new(Contrast::new("image.contrast")) as BoxedImageOp,
        OpDescriptor {
            id: "image.contrast".into(),
            display_name: "Contrast".into(),
            category: OpCategory::Filter,
            schema_json: imgcore_schema::contrast_sat_vibrance_schema(),
        },
    );

    // --- Crop / Rotate / Flip ---
    registry.register(
        Box::new(CropRotateFlip::new("image.crop_rotate_flip")) as BoxedImageOp,
        OpDescriptor {
            id: "image.crop_rotate_flip".into(),
            display_name: "Crop / Rotate / Flip".into(),
            category: OpCategory::Geometry,
            schema_json: imgcore_schema::crop_rotate_flip_schema(),
        },
    );

    // --- Metadata ---
    registry.register(
        Box::new(MetadataNode::new("image.metadata")) as BoxedImageOp,
        OpDescriptor {
            id: "image.metadata".into(),
            display_name: "Metadata".into(),
            category: OpCategory::Metadata,
            schema_json: imgcore_schema::metadata_schema(),
        },
    );

    // --- Color Space ---
    registry.register(
        Box::new(ColorSpace::new("image.color_space")) as BoxedImageOp,
        OpDescriptor {
            id: "image.color_space".into(),
            display_name: "Color Space".into(),
            category: OpCategory::Color,
            schema_json: imgcore_schema::color_space_schema(),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证所有 10 个算子均可正确注册与查询。
    #[test]
    fn register_all_10_operators() {
        let mut registry = OpRegistry::new();
        register_all(&mut registry);

        let expected_ids = [
            "image.input",
            "image.output",
            "image.exposure",
            "image.tone_curve",
            "image.levels",
            "image.white_balance",
            "image.contrast",
            "image.crop_rotate_flip",
            "image.metadata",
            "image.color_space",
        ];

        for id in &expected_ids {
            assert!(registry.get(id).is_some(), "算子 {id} 未被注册");
        }

        let descriptors = registry.list();
        assert_eq!(
            descriptors.len(),
            10,
            "期望 10 个算子,得到 {}",
            descriptors.len()
        );
    }
}
