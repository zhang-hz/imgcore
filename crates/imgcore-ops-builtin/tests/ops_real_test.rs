//! 集成测试: 验证所有 9 个内置算子的 process() 实际行为。

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_ops_builtin::ops::{
    color_space::ColorSpace, contrast::Contrast, crop_rotate_flip::CropRotateFlip,
    exposure::Exposure, levels::Levels, metadata::MetadataNode, tone_curve::ToneCurve,
    white_balance::WhiteBalance,
};
use imgcore_ops_sdk::{ImageOp, OpContext};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// 创建一个 width x height 的 RGBA 图像,并将每个像素的 R/G/B 设为由 fill 循环填充的值,
/// Alpha 设置为 1.0。
fn make_rgba(width: u32, height: u32, fill: &[f32]) -> SharedImage {
    let mut img = ImageF32::new(width, height, 4, ColorSpaceTag::Srgb).unwrap();
    let stride = img.stride_pixels() as usize;
    for y in 0..height {
        for x in 0..width {
            let start = y as usize * stride + x as usize * 4;
            for c in 0..3 {
                img.as_slice_mut()[start + c] = fill[c % fill.len()];
            }
            img.as_slice_mut()[start + 3] = 1.0; // alpha
        }
    }
    Arc::new(img)
}

/// 获取 x,y 位置的 RGBA 像素值。
fn get_pixel(img: &ImageF32, x: u32, y: u32) -> [f32; 4] {
    let p = img.pixel(x, y);
    let mut out = [0.0f32; 4];
    for (i, v) in p.iter().enumerate() {
        out[i] = *v;
    }
    out
}

// ---------------------------------------------------------------------------
// Exposure
// ---------------------------------------------------------------------------

#[test]
fn test_exposure_multiplies_rgb() {
    let img = make_rgba(2, 2, &[0.1, 0.2, 0.3]);
    let mut op = Exposure::new("test");
    op.set_params(serde_json::json!({"ev": 1.0})).unwrap();

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    assert_eq!(result.len(), 1);

    let out = result[0].as_ref();
    let px = get_pixel(out, 0, 0);
    let factor = 2.0f32.powf(1.0); // 2.0
    assert!((px[0] - 0.1 * factor).abs() < 1e-5, "R: {}", px[0]);
    assert!((px[1] - 0.2 * factor).abs() < 1e-5, "G: {}", px[1]);
    assert!((px[2] - 0.3 * factor).abs() < 1e-5, "B: {}", px[2]);
    assert!((px[3] - 1.0).abs() < 1e-5, "A: {}", px[3]);
}

// ---------------------------------------------------------------------------
// ToneCurve
// ---------------------------------------------------------------------------

#[test]
fn test_tone_curve_identity() {
    let img = make_rgba(2, 2, &[0.3, 0.7, 0.5]);
    let op = ToneCurve::new("test");
    // Identity curves: [0.0, 1.0] (default)

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    let out = result[0].as_ref();
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.3).abs() < 1e-5, "R: {}", px[0]);
    assert!((px[1] - 0.7).abs() < 1e-5, "G: {}", px[1]);
    assert!((px[2] - 0.5).abs() < 1e-5, "B: {}", px[2]);
    assert!((px[3] - 1.0).abs() < 1e-5, "A: {}", px[3]);
}

// ---------------------------------------------------------------------------
// Levels
// ---------------------------------------------------------------------------

#[test]
fn test_levels_identity() {
    let img = make_rgba(2, 2, &[0.3, 0.7, 0.5]);
    let op = Levels::new("test");
    // Default: black=0.0, white=1.0, gamma=1.0

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    let out = result[0].as_ref();
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.3).abs() < 1e-5, "R: {}", px[0]);
    assert!((px[1] - 0.7).abs() < 1e-5, "G: {}", px[1]);
    assert!((px[2] - 0.5).abs() < 1e-5, "B: {}", px[2]);
    assert!((px[3] - 1.0).abs() < 1e-5, "A: {}", px[3]);
}

// ---------------------------------------------------------------------------
// WhiteBalance
// ---------------------------------------------------------------------------

#[test]
fn test_white_balance_neutral() {
    let img = make_rgba(2, 2, &[0.5, 0.5, 0.5]);
    let op = WhiteBalance::new("test");
    // Default: temp=6500.0, tint=0.0 → multipliers are all 1.0

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    let out = result[0].as_ref();
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.5).abs() < 1e-5, "R: {}", px[0]);
    assert!((px[1] - 0.5).abs() < 1e-5, "G: {}", px[1]);
    assert!((px[2] - 0.5).abs() < 1e-5, "B: {}", px[2]);
    assert!((px[3] - 1.0).abs() < 1e-5, "A: {}", px[3]);
}

// ---------------------------------------------------------------------------
// Contrast
// ---------------------------------------------------------------------------

#[test]
fn test_contrast_neutral() {
    let img = make_rgba(2, 2, &[0.4, 0.6, 0.8]);
    let op = Contrast::new("test");
    // Default: contrast=0.0, saturation=0.0 → identity

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    let out = result[0].as_ref();
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.4).abs() < 1e-5, "R: {}", px[0]);
    assert!((px[1] - 0.6).abs() < 1e-5, "G: {}", px[1]);
    assert!((px[2] - 0.8).abs() < 1e-5, "B: {}", px[2]);
    assert!((px[3] - 1.0).abs() < 1e-5, "A: {}", px[3]);
}

/// contrast 主参数行为（audit F27）：非默认参数必须改变输出。
#[test]
fn test_contrast_main_params_change_output() {
    let img = make_rgba(2, 2, &[0.4, 0.6, 0.8]);
    let mut op = Contrast::new("test");
    // 中性参数 → 恒等
    op.set_params(serde_json::json!({"contrast": 0.0, "saturation": 0.0, "vibrance": 0.0}))
        .unwrap();
    let neutral = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px_neutral = get_pixel(neutral[0].as_ref(), 0, 0);

    // contrast=0.5：中点 0.5 之上被拉伸（0.6 → 0.65）
    op.set_params(serde_json::json!({"contrast": 0.5, "saturation": 0.0, "vibrance": 0.0}))
        .unwrap();
    let out = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px = get_pixel(out[0].as_ref(), 0, 0);
    assert!((px[0] - 0.35).abs() < 1e-5, "contrast darkens <0.5: {}", px[0]);
    assert!((px[1] - 0.65).abs() < 1e-5, "contrast brightens >0.5: {}", px[1]);
    assert!(px_neutral != px, "contrast must change output");

    // saturation=0.5：偏离灰的通道被增强（r<luma 更暗、g/b 更亮）
    op.set_params(serde_json::json!({"contrast": 0.0, "saturation": 0.5, "vibrance": 0.0}))
        .unwrap();
    let out_s = op.process(&mut OpContext::default(), &[img]).unwrap();
    let px_s = get_pixel(out_s[0].as_ref(), 0, 0);
    assert!(px_s != px_neutral, "saturation must change output");
}

/// white_balance 主参数行为（audit F27）：temperature/tint 必须改变输出。
#[test]
fn test_white_balance_main_params_change_output() {
    let img = make_rgba(2, 2, &[0.5, 0.5, 0.5]);
    let mut op = WhiteBalance::new("test");
    // 中性参数 → 恒等
    op.set_params(serde_json::json!({"temperature": 6500.0, "tint": 0.0}))
        .unwrap();
    let neutral = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px_neutral = get_pixel(neutral[0].as_ref(), 0, 0);
    assert!((px_neutral[0] - 0.5).abs() < 1e-5);

    // temperature=9000：偏暖（r 升、b 降）
    op.set_params(serde_json::json!({"temperature": 9000.0, "tint": 0.0}))
        .unwrap();
    let out = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px = get_pixel(out[0].as_ref(), 0, 0);
    assert!(px[0] > 0.5 + 1e-4, "warm temp boosts R: {}", px[0]);
    assert!(px[2] < 0.5 - 1e-4, "warm temp cuts B: {}", px[2]);

    // tint=100：偏品红（g 降）
    op.set_params(serde_json::json!({"temperature": 6500.0, "tint": 100.0}))
        .unwrap();
    let out_t = op.process(&mut OpContext::default(), &[img]).unwrap();
    let px_t = get_pixel(out_t[0].as_ref(), 0, 0);
    assert!(px_t[1] < 0.5 - 1e-4, "positive tint cuts G: {}", px_t[1]);
}

/// levels 主参数行为（audit F27）：black/white/gamma 必须改变输出。
#[test]
fn test_levels_main_params_change_output() {
    let img = make_rgba(2, 2, &[0.3, 0.7, 0.5]);
    let mut op = Levels::new("test");
    // 中性参数 → 恒等
    op.set_params(serde_json::json!({"black_point": 0.0, "white_point": 1.0, "gamma": 1.0}))
        .unwrap();
    let neutral = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px_neutral = get_pixel(neutral[0].as_ref(), 0, 0);
    assert!((px_neutral[0] - 0.3).abs() < 1e-5);

    // black=0.2/white=0.8：动态范围压缩后拉伸（0.3 → 0.1667）
    op.set_params(serde_json::json!({"black_point": 0.2, "white_point": 0.8, "gamma": 1.0}))
        .unwrap();
    let out = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px = get_pixel(out[0].as_ref(), 0, 0);
    assert!((px[0] - 1.0 / 6.0).abs() < 1e-5, "levels remap dark: {}", px[0]);

    // gamma=0.5：提亮（0.5^0.5 ≈ 0.707）
    op.set_params(serde_json::json!({"black_point": 0.0, "white_point": 1.0, "gamma": 0.5}))
        .unwrap();
    let out_g = op.process(&mut OpContext::default(), &[img]).unwrap();
    let px_g = get_pixel(out_g[0].as_ref(), 0, 0);
    assert!((px_g[2] - 0.5f32.powf(0.5)).abs() < 1e-5, "gamma brightens: {}", px_g[2]);
}

/// tone_curve 主参数行为（audit F27）：非恒等曲线必须改变输出。
#[test]
fn test_tone_curve_main_params_change_output() {
    let img = make_rgba(2, 2, &[0.3, 0.7, 0.5]);
    let mut op = ToneCurve::new("test");
    // 恒等曲线 → 恒等
    op.set_params(serde_json::json!({
        "curve_r": [0.0, 1.0], "curve_g": [0.0, 1.0], "curve_b": [0.0, 1.0]
    }))
    .unwrap();
    let neutral = op.process(&mut OpContext::default(), &[img.clone()]).unwrap();
    let px_neutral = get_pixel(neutral[0].as_ref(), 0, 0);
    assert!((px_neutral[0] - 0.3).abs() < 1e-5);

    // 提亮曲线：中点 0.5 → 0.7
    op.set_params(serde_json::json!({
        "curve_r": [0.0, 0.7, 1.0],
        "curve_g": [0.0, 0.7, 1.0],
        "curve_b": [0.0, 0.7, 1.0]
    }))
    .unwrap();
    let out = op.process(&mut OpContext::default(), &[img]).unwrap();
    let px = get_pixel(out[0].as_ref(), 0, 0);
    // R=0.3 → 曲线分段 [0,0.7,1] 线性插值 → 0.42
    assert!((px[0] - 0.42).abs() < 1e-5, "curve maps 0.3 → 0.42: {}", px[0]);
    assert!(px != px_neutral, "tone curve must change output");
}

// ---------------------------------------------------------------------------
// CropRotateFlip
// ---------------------------------------------------------------------------

#[test]
fn test_crop_rectangle() {
    let img = make_rgba(4, 4, &[0.1, 0.2, 0.3]);
    let mut op = CropRotateFlip::new("test");
    op.set_params(serde_json::json!({
        "x": 1,
        "y": 1,
        "width": 2,
        "height": 2
    }))
    .unwrap();

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    assert_eq!(result.len(), 1);

    let out = result[0].as_ref();
    assert_eq!(out.width(), 2, "width");
    assert_eq!(out.height(), 2, "height");
    assert_eq!(out.channels(), 4, "channels");
}

// ---------------------------------------------------------------------------
// MetadataNode
// ---------------------------------------------------------------------------

#[test]
fn test_metadata_node_passthrough() {
    let img = make_rgba(3, 3, &[0.1, 0.2, 0.3]);
    let op = MetadataNode::new("test");

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    assert_eq!(result.len(), 1);

    let out = result[0].as_ref();
    assert_eq!(out.width(), 3);
    assert_eq!(out.height(), 3);
    assert_eq!(out.channels(), 4);
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.1).abs() < 1e-5);
    assert!((px[1] - 0.2).abs() < 1e-5);
    assert!((px[2] - 0.3).abs() < 1e-5);
}

// ---------------------------------------------------------------------------
// ColorSpace
// ---------------------------------------------------------------------------

#[test]
fn test_color_space_passthrough() {
    let img = make_rgba(3, 3, &[0.4, 0.5, 0.6]);
    let op = ColorSpace::new("test");

    let result = op.process(&mut OpContext::default(), &[img]).unwrap();
    assert_eq!(result.len(), 1);

    let out = result[0].as_ref();
    assert_eq!(out.width(), 3);
    assert_eq!(out.height(), 3);
    assert_eq!(out.channels(), 4);
    let px = get_pixel(out, 0, 0);
    assert!((px[0] - 0.4).abs() < 1e-5);
    assert!((px[1] - 0.5).abs() < 1e-5);
    assert!((px[2] - 0.6).abs() < 1e-5);
}
