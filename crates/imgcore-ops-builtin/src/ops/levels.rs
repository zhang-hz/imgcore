//! Levels operator: black/white point + gamma adjustment.
//!
//! SIMD-accelerated (SSE2 on x86_64) for the linear part of the formula:
//! `(p - black) * inv_range, clamp [0,1]`. The pow(gamma) step uses a scalar
//! fallback per channel since f32::powf is not vectorizable on SSE2.

use imgcore_buffer::{cow_clone_for_write_mut, ColorSpaceTag, ImageF32, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, PortMeta};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::OnceLock;

/// 端口元信息：单输入 `in` / 单输出 `out`（与前端连接约定一致）。
fn port_meta() -> (Vec<PortMeta>, Vec<PortMeta>) {
    let input = PortMeta::new("in", 4, ColorSpaceTag::Srgb);
    let output = PortMeta::new("out", 4, ColorSpaceTag::Srgb);
    (vec![input], vec![output])
}

/// Levels operator.
#[derive(Serialize, Deserialize, Clone)]
pub struct Levels {
    id: String,
    params: Value,
}

impl Levels {
    /// Create a Levels operator instance.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "black_point": 0.0,
                "white_point": 1.0,
                "gamma": 1.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::levels_schema)
    }
}

impl ImageOp for Levels {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        Self::schema_static()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, mut params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        // 先合并 schema 默认值再校验（audit F19：set_params 从不执行 schema 校验）。
        imgcore_schema::fill_defaults(Self::schema_static(), &mut params);
        imgcore_schema::validate(Self::schema_static(), &params)
            .map_err(|e| imgcore_ops_sdk::SchemaError::ValidationError(e.to_string()))?;
        self.params = params;
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn inputs_meta(&self) -> &[PortMeta] {
        static META: OnceLock<(Vec<PortMeta>, Vec<PortMeta>)> = OnceLock::new();
        &META.get_or_init(port_meta).0
    }
    fn outputs_meta(&self) -> &[PortMeta] {
        static META: OnceLock<(Vec<PortMeta>, Vec<PortMeta>)> = OnceLock::new();
        &META.get_or_init(port_meta).1
    }

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    /// Process the image: apply black/white point mapping and gamma correction.
    ///
    /// `v' = ((v - black) / (white - black)).clamp(0, 1).powf(gamma)`,
    /// alpha is preserved unchanged.
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let black = self.params["black_point"].as_f64().unwrap_or(0.0) as f32;
        let white = self.params["white_point"].as_f64().unwrap_or(1.0) as f32;
        let gamma = self.params["gamma"].as_f64().unwrap_or(1.0) as f32;
        let gamma = gamma.max(f32::EPSILON);
        let range = if (white - black).abs() > f32::EPSILON {
            white - black
        } else {
            1.0
        };
        let inv_range = 1.0 / range;

        // audit F24：按需拷贝——唯一所有权时零拷贝原地写（executor 单消费者
        // 取所有权后，管线链上除首个算子外全程零拷贝），共享时深拷贝。
        let (output, _) = cow_clone_for_write_mut(img, |out_mut| {
            apply_levels_safe(out_mut, black, inv_range, gamma);
        })
        .map_err(|e| OpError::internal_msg(format!("cow clone failed: {e}")))?;

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![output])
    }
}

// --- SIMD / Scalar core ---

/// Platform-agnostic entry point.
#[inline]
pub fn apply_levels_safe(img: &mut ImageF32, black: f32, inv_range: f32, gamma: f32) {
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { apply_levels_sse(img, black, inv_range, gamma) }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        apply_levels_scalar(img, black, inv_range, gamma);
    }
}

/// SSE2 fast path: linear map with SSE, then per-channel scalar `powf`.
///
/// The linear `(p - black) * inv_range, clamp [0,1]` is fully vectorizable.
/// The subsequent `powf(gamma)` falls back to scalar per channel since SSE2
/// has no log/exp primitive. Alpha is preserved.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn apply_levels_sse(img: &mut ImageF32, black: f32, inv_range: f32, gamma: f32) {
    use std::arch::x86_64::*;

    if img.channels() != 4 {
        apply_levels_scalar(img, black, inv_range, gamma);
        return;
    }

    let w = img.width() as usize;
    let h = img.height() as usize;
    let stride = img.stride_pixels() as usize;
    let pixels = img.as_slice_mut();

    unsafe {
        let v_black = _mm_set1_ps(black);
        let v_inv = _mm_set1_ps(inv_range);
        let v_zero = _mm_setzero_ps();
        let v_one = _mm_set1_ps(1.0);
        let rgb_mask = _mm_set_ps(0.0, 1.0, 1.0, 1.0);
        let alpha_mask = _mm_set_ps(1.0, 0.0, 0.0, 0.0);

        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * 4;
                let ptr = pixels.as_mut_ptr().add(start);
                let v = _mm_loadu_ps(ptr);
                let v_alpha = _mm_mul_ps(v, alpha_mask);
                let v_rgb = _mm_mul_ps(v, rgb_mask);
                // (p - black) * inv_range, clamp [0,1]
                let v_shifted = _mm_sub_ps(v_rgb, v_black);
                let v_norm = _mm_mul_ps(v_shifted, v_inv);
                let v_clamped = _mm_min_ps(_mm_max_ps(v_norm, v_zero), v_one);
                // Pow per channel (scalar fallback). Store/load to round-trip.
                let mut arr = [0f32; 4];
                _mm_storeu_ps(arr.as_mut_ptr(), v_clamped);
                arr[0] = arr[0].powf(gamma);
                arr[1] = arr[1].powf(gamma);
                arr[2] = arr[2].powf(gamma);
                // 修复 audit F19：black_point<0（或 white<black）时 v_clamped 的
                // alpha lane 非 0（(0-black)*inv_range 被 clamp 在 [0,1] 内非 0），
                // 必须先清零再与原始 alpha 相加，与标量路径一致。
                arr[3] = 0.0;
                let v_pow = _mm_loadu_ps(arr.as_ptr());
                let result = _mm_add_ps(v_pow, v_alpha);
                _mm_storeu_ps(ptr, result);
            }
        }
    }
}

/// Scalar implementation.
pub fn apply_levels_scalar(img: &mut ImageF32, black: f32, inv_range: f32, gamma: f32) {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let stride = img.stride_pixels() as usize;
    let ch = img.channels() as usize;
    let rgb = ch.min(3);
    let pixels = img.as_slice_mut();

    for y in 0..h {
        for x in 0..w {
            let start = y * stride + x * ch;
            for c in 0..rgb {
                let p = pixels[start + c];
                let v = ((p - black) * inv_range).clamp(0.0, 1.0).powf(gamma);
                pixels[start + c] = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use super::*;
    use imgcore_test_utils::gradient;

    fn approx_eq(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() < eps
    }

    /// Reference implementation (inlined from original).
    fn reference_levels(img: &mut ImageF32, black: f32, inv_range: f32, gamma: f32) {
        let w = img.width() as usize;
        let h = img.height() as usize;
        let stride = img.stride_pixels() as usize;
        let ch = img.channels() as usize;
        let rgb = ch.min(3);
        let pixels = img.as_slice_mut();
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * ch;
                for c in 0..rgb {
                    let p = pixels[start + c];
                    let v = ((p - black) * inv_range).clamp(0.0, 1.0).powf(gamma);
                    pixels[start + c] = v;
                }
            }
        }
    }

    #[test]
    fn test_scalar_matches_reference() {
        let img = gradient(32, 24);
        let black = 0.1f32;
        let white = 0.9f32;
        let gamma = 1.4f32;
        let inv_range = 1.0 / (white - black);

        let mut ref_out = (*img).clone();
        reference_levels(&mut ref_out, black, inv_range, gamma);

        let mut scalar_out = (*img).clone();
        apply_levels_scalar(&mut scalar_out, black, inv_range, gamma);

        let a = ref_out.as_slice();
        let b = scalar_out.as_slice();
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert!(
                approx_eq(*x, *y, 1e-6),
                "mismatch at {i}: ref={x} scalar={y}"
            );
        }
    }

    #[test]
    fn test_safe_matches_scalar() {
        let img = gradient(640, 480);
        let black = 0.05f32;
        let white = 0.95f32;
        let gamma = 0.7f32;
        let inv_range = 1.0 / (white - black);

        let mut scalar_out = (*img).clone();
        apply_levels_scalar(&mut scalar_out, black, inv_range, gamma);

        let mut safe_out = (*img).clone();
        apply_levels_safe(&mut safe_out, black, inv_range, gamma);

        let s = scalar_out.as_slice();
        let d = safe_out.as_slice();
        for (i, (a, b)) in s.iter().zip(d.iter()).enumerate() {
            // f32::powf should produce identical results on the same platform.
            assert!(
                approx_eq(*a, *b, 1e-6),
                "scalar vs safe mismatch at {i}: {a} vs {b}"
            );
        }
    }

    /// 负 black_point（audit F19 回归）：SSE 路径 alpha 不得被污染，结果与标量一致。
    #[test]
    fn test_safe_matches_scalar_negative_black() {
        let img = gradient(640, 480);
        let black = -0.2f32;
        let white = 0.9f32;
        let gamma = 0.8f32;
        let inv_range = 1.0 / (white - black);

        let mut scalar_out = (*img).clone();
        apply_levels_scalar(&mut scalar_out, black, inv_range, gamma);

        let mut safe_out = (*img).clone();
        apply_levels_safe(&mut safe_out, black, inv_range, gamma);

        let s = scalar_out.as_slice();
        let d = safe_out.as_slice();
        for (i, (a, b)) in s.iter().zip(d.iter()).enumerate() {
            assert!(
                approx_eq(*a, *b, 1e-6),
                "scalar vs safe mismatch at {i}: {a} vs {b}"
            );
        }
    }

    /// 负 black_point 时 alpha 保持不变（SSE 路径回归保护）。
    #[test]
    fn test_alpha_unchanged_negative_black() {
        use imgcore_buffer::{ColorSpaceTag, ImageF32};
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
        for y in 0..4 {
            for x in 0..4 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 0.42]);
            }
        }
        apply_levels_safe(&mut img, -0.5, 1.0 / 1.5, 1.2);
        for y in 0..4 {
            for x in 0..4 {
                let px = img.pixel(x, y);
                assert!(approx_eq(px[3], 0.42, 1e-6), "alpha mutated: {}", px[3]);
            }
        }
    }

    #[test]
    fn test_identity() {
        // black=0, white=1, gamma=1 => identity on in-range values.
        let img = gradient(32, 24);
        let mut out = (*img).clone();
        apply_levels_safe(&mut out, 0.0, 1.0, 1.0);
        let a = img.as_slice();
        let b = out.as_slice();
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert!(
                approx_eq(*x, *y, 1e-6),
                "identity mismatch at {i}: {x} vs {y}"
            );
        }
    }

    #[test]
    fn test_alpha_unchanged() {
        use imgcore_buffer::{ColorSpaceTag, ImageF32};
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
        for y in 0..4 {
            for x in 0..4 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 0.42]);
            }
        }
        apply_levels_safe(&mut img, 0.0, 1.0, 2.0);
        for y in 0..4 {
            for x in 0..4 {
                let px = img.pixel(x, y);
                assert!(approx_eq(px[3], 0.42, 1e-6), "alpha mutated: {}", px[3]);
            }
        }
    }
}
