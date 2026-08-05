//! Contrast operator: contrast + saturation.
//!
//! SIMD-accelerated (SSE2 on x86_64) for the per-channel contrast step.
//! Saturation uses a scalar fallback because luma is a horizontal sum, which
//! SSE2 cannot compute in a single instruction.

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

/// Contrast operator.
#[derive(Serialize, Deserialize, Clone)]
pub struct Contrast {
    id: String,
    params: Value,
}

impl Contrast {
    /// Create a Contrast operator instance.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "contrast": 0.0,
                "saturation": 0.0,
                "vibrance": 0.0
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::contrast_sat_vibrance_schema)
    }
}

impl ImageOp for Contrast {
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

    /// Process the image: apply contrast and saturation adjustment.
    ///
    /// Contrast uses midpoint-based scaling; saturation uses luminance-weighted
    /// blending on RGB channels only. Vibrance uses a per-pixel saturation
    /// weight so low-saturation pixels are adjusted more than already-vivid
    /// ones (肤色保护近似). Alpha is preserved.
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let contrast = self.params["contrast"].as_f64().unwrap_or(0.0) as f32;
        let saturation = self.params["saturation"].as_f64().unwrap_or(0.0) as f32;
        let vibrance = self.params["vibrance"].as_f64().unwrap_or(0.0) as f32;

        // audit F24：按需拷贝——唯一所有权时零拷贝原地写（executor 单消费者
        // 取所有权后，管线链上除首个算子外全程零拷贝），共享时深拷贝。
        let (output, _) = cow_clone_for_write_mut(img, |out_mut| {
            apply_contrast_sat_safe(out_mut, contrast, saturation, vibrance);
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
pub fn apply_contrast_sat_safe(img: &mut ImageF32, contrast: f32, saturation: f32, vibrance: f32) {
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { apply_contrast_sat_sse(img, contrast, saturation, vibrance) }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        apply_contrast_sat_scalar(img, contrast, saturation, vibrance);
    }
}

/// SSE2 fast path: per-pixel contrast via SSE2, per-pixel scalar saturation.
///
/// The contrast step `(p - 0.5) * (1 + contrast) + 0.5, clamp [0,1]` is fully
/// SIMD-vectorizable per channel. The saturation step requires a horizontal
/// dot product (luma = 0.299*r + 0.587*g + 0.114*b), which is computed in
/// scalar to keep the implementation simple and portable.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn apply_contrast_sat_sse(img: &mut ImageF32, contrast: f32, saturation: f32, vibrance: f32) {
    use std::arch::x86_64::*;

    if img.channels() != 4 {
        apply_contrast_sat_scalar(img, contrast, saturation, vibrance);
        return;
    }

    let w = img.width() as usize;
    let h = img.height() as usize;
    let stride = img.stride_pixels() as usize;
    let pixels = img.as_slice_mut();

    let v_half = _mm_set1_ps(0.5);
    let v_c_factor = _mm_set1_ps(1.0 + contrast);
    let v_zero = _mm_setzero_ps();
    let v_one = _mm_set1_ps(1.0);
    let rgb_mask = _mm_set_ps(0.0, 1.0, 1.0, 1.0);
    let alpha_mask = _mm_set_ps(1.0, 0.0, 0.0, 0.0);

    let s_factor = 1.0 + saturation;

    unsafe {
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * 4;
                let ptr = pixels.as_mut_ptr().add(start);
                let v = _mm_loadu_ps(ptr);
                let v_alpha = _mm_mul_ps(v, alpha_mask);

                // --- Contrast: (p - 0.5) * (1 + contrast) + 0.5, clamp ---
                let v_rgb = _mm_mul_ps(v, rgb_mask);
                let v_shifted = _mm_sub_ps(v_rgb, v_half);
                let v_scaled = _mm_mul_ps(v_shifted, v_c_factor);
                let v_added = _mm_add_ps(v_scaled, v_half);
                let v_contrast = _mm_min_ps(_mm_max_ps(v_added, v_zero), v_one);

                // Extract RGB to scalars for saturation (needs luma).
                let mut arr = [0f32; 4];
                _mm_storeu_ps(arr.as_mut_ptr(), v_contrast);
                let r = arr[0];
                let g = arr[1];
                let b = arr[2];

                if saturation != 0.0 {
                    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                    let nr = luma + (r - luma) * s_factor;
                    let ng = luma + (g - luma) * s_factor;
                    let nb = luma + (b - luma) * s_factor;
                    // Original spec does NOT clamp saturation output.
                    arr[0] = nr;
                    arr[1] = ng;
                    arr[2] = nb;
                }

                if vibrance != 0.0 {
                    // 必须读取 saturation 之后的最新值（与标量路径顺序一致）。
                    let r = arr[0];
                    let g = arr[1];
                    let b = arr[2];
                    let maxc = r.max(g).max(b);
                    let minc = r.min(g).min(b);
                    let sat = maxc - minc;
                    // 低饱和像素调整幅度大（肤色保护近似）：f = 1 + vibrance*(1-sat)。
                    let v_factor = 1.0 + vibrance * (1.0 - sat);
                    let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                    arr[0] = luma + (r - luma) * v_factor;
                    arr[1] = luma + (g - luma) * v_factor;
                    arr[2] = luma + (b - luma) * v_factor;
                }

                // 修复 audit F19：contrast<0 时 v_contrast 的 alpha lane 非 0
                //（(0-0.5)*(1+contrast)+0.5 = -0.5*contrast > 0），必须先清零
                // 再与原始 alpha 相加，与标量路径一致。
                arr[3] = 0.0;
                let v_final = _mm_loadu_ps(arr.as_ptr());
                let result = _mm_add_ps(v_final, v_alpha);
                _mm_storeu_ps(ptr, result);
            }
        }
    }
}

/// Scalar implementation: per-pixel contrast then saturation, alpha preserved.
pub fn apply_contrast_sat_scalar(img: &mut ImageF32, contrast: f32, saturation: f32, vibrance: f32) {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let stride = img.stride_pixels() as usize;
    let ch = img.channels() as usize;
    let rgb = ch.min(3);
    let pixels = img.as_slice_mut();

    let c_factor = 1.0 + contrast;
    let s_factor = 1.0 + saturation;

    for y in 0..h {
        for x in 0..w {
            let start = y * stride + x * ch;
            // Contrast
            for c in 0..rgb {
                let p = pixels[start + c];
                pixels[start + c] = ((p - 0.5) * c_factor + 0.5).clamp(0.0, 1.0);
            }
            // Saturation then Vibrance (RGB only) — 顺序与 SSE 路径一致。
            if rgb == 3 && saturation != 0.0 {
                let r = pixels[start];
                let g = pixels[start + 1];
                let b = pixels[start + 2];
                let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                pixels[start] = luma + (r - luma) * s_factor;
                pixels[start + 1] = luma + (g - luma) * s_factor;
                pixels[start + 2] = luma + (b - luma) * s_factor;
            }
            if rgb == 3 && vibrance != 0.0 {
                let r = pixels[start];
                let g = pixels[start + 1];
                let b = pixels[start + 2];
                let maxc = r.max(g).max(b);
                let minc = r.min(g).min(b);
                let sat = maxc - minc;
                // 低饱和像素调整幅度大（肤色保护近似）：f = 1 + vibrance*(1-sat)。
                let v_factor = 1.0 + vibrance * (1.0 - sat);
                let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                pixels[start] = luma + (r - luma) * v_factor;
                pixels[start + 1] = luma + (g - luma) * v_factor;
                pixels[start + 2] = luma + (b - luma) * v_factor;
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

    /// Reference (inlined from original): contrast → saturation → vibrance 顺序。
    fn reference(img: &mut ImageF32, contrast: f32, saturation: f32, vibrance: f32) {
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
                    pixels[start + c] = ((p - 0.5) * (1.0 + contrast) + 0.5).clamp(0.0, 1.0);
                }
                if rgb == 3 {
                    if saturation != 0.0 {
                        let r = pixels[start];
                        let g = pixels[start + 1];
                        let b = pixels[start + 2];
                        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                        pixels[start] = luma + (r - luma) * (1.0 + saturation);
                        pixels[start + 1] = luma + (g - luma) * (1.0 + saturation);
                        pixels[start + 2] = luma + (b - luma) * (1.0 + saturation);
                    }
                    if vibrance != 0.0 {
                        let r = pixels[start];
                        let g = pixels[start + 1];
                        let b = pixels[start + 2];
                        let maxc = r.max(g).max(b);
                        let minc = r.min(g).min(b);
                        let sat = maxc - minc;
                        let v_factor = 1.0 + vibrance * (1.0 - sat);
                        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                        pixels[start] = luma + (r - luma) * v_factor;
                        pixels[start + 1] = luma + (g - luma) * v_factor;
                        pixels[start + 2] = luma + (b - luma) * v_factor;
                    }
                }
            }
        }
    }

    #[test]
    fn test_scalar_matches_reference() {
        let img = gradient(32, 24);
        let contrast = 0.3f32;
        let saturation = -0.2f32;
        let vibrance = 0.4f32;

        let mut ref_out = (*img).clone();
        reference(&mut ref_out, contrast, saturation, vibrance);

        let mut scalar_out = (*img).clone();
        apply_contrast_sat_scalar(&mut scalar_out, contrast, saturation, vibrance);

        let a = ref_out.as_slice();
        let b = scalar_out.as_slice();
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert!(
                approx_eq(*x, *y, 1e-6),
                "mismatch at {i}: ref={x} scalar={y}"
            );
        }
    }

    /// SSE 与标量一致：正参数（含 vibrance）。
    #[test]
    fn test_safe_matches_scalar() {
        let img = gradient(640, 480);
        let contrast = 0.2f32;
        let saturation = 0.15f32;
        let vibrance = 0.3f32;

        let mut scalar_out = (*img).clone();
        apply_contrast_sat_scalar(&mut scalar_out, contrast, saturation, vibrance);

        let mut safe_out = (*img).clone();
        apply_contrast_sat_safe(&mut safe_out, contrast, saturation, vibrance);

        let s = scalar_out.as_slice();
        let d = safe_out.as_slice();
        for (i, (a, b)) in s.iter().zip(d.iter()).enumerate() {
            assert!(
                approx_eq(*a, *b, 1e-5),
                "scalar vs safe mismatch at {i}: {a} vs {b}"
            );
        }
    }

    /// 负 contrast（audit F19 回归）：SSE 路径 alpha 不得被污染，结果与标量一致。
    #[test]
    fn test_safe_matches_scalar_negative_contrast() {
        let img = gradient(640, 480);
        let contrast = -0.5f32;
        let saturation = -0.4f32;
        let vibrance = -0.3f32;

        let mut scalar_out = (*img).clone();
        apply_contrast_sat_scalar(&mut scalar_out, contrast, saturation, vibrance);

        let mut safe_out = (*img).clone();
        apply_contrast_sat_safe(&mut safe_out, contrast, saturation, vibrance);

        let s = scalar_out.as_slice();
        let d = safe_out.as_slice();
        for (i, (a, b)) in s.iter().zip(d.iter()).enumerate() {
            assert!(
                approx_eq(*a, *b, 1e-5),
                "scalar vs safe mismatch at {i}: {a} vs {b}"
            );
        }
    }

    /// 负 contrast 时 alpha 保持不变（SSE 路径回归保护）。
    #[test]
    fn test_alpha_unchanged_negative_contrast() {
        use imgcore_buffer::{ColorSpaceTag, ImageF32};
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
        for y in 0..4 {
            for x in 0..4 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 0.42]);
            }
        }
        apply_contrast_sat_safe(&mut img, -0.8, 0.5, 0.5);
        for y in 0..4 {
            for x in 0..4 {
                let px = img.pixel(x, y);
                assert!(approx_eq(px[3], 0.42, 1e-6), "alpha mutated: {}", px[3]);
            }
        }
    }

    #[test]
    fn test_identity() {
        let img = gradient(32, 24);
        let mut out = (*img).clone();
        apply_contrast_sat_safe(&mut out, 0.0, 0.0, 0.0);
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
        apply_contrast_sat_safe(&mut img, 0.5, 0.3, 0.3);
        for y in 0..4 {
            for x in 0..4 {
                let px = img.pixel(x, y);
                assert!(approx_eq(px[3], 0.42, 1e-6), "alpha mutated: {}", px[3]);
            }
        }
    }

    /// 算子级：vibrance 参数必须生效（死参数回归保护，audit F19）。
    #[test]
    fn test_vibrance_parameter_effective() {
        use imgcore_buffer::{ColorSpaceTag, ImageF32};
        // 低饱和偏暖像素（r > luma）：vibrance>0 增强、vibrance<0 减弱
        let make = || {
            let mut img = ImageF32::new(1, 1, 4, ColorSpaceTag::Srgb).unwrap();
            img.pixel_mut(0, 0).copy_from_slice(&[0.5, 0.45, 0.4, 1.0]);
            img
        };

        let run = |vibrance: f64| -> f32 {
            let img = make();
            let mut op = Contrast::new("test");
            op.set_params(serde_json::json!({
                "contrast": 0.0, "saturation": 0.0, "vibrance": vibrance
            }))
            .unwrap();
            let result = op.process(&mut OpContext::default(), &[Arc::new(img)]).unwrap();
            result[0].pixel(0, 0)[0]
        };

        let neutral = run(0.0);
        let boosted = run(1.0);
        let reduced = run(-1.0);
        assert!(neutral - 0.5 < 1e-5, "neutral should be identity: {neutral}");
        assert!(
            boosted > neutral + 1e-4,
            "vibrance>0 must boost low-sat pixels: {boosted} vs {neutral}"
        );
        assert!(
            reduced < neutral - 1e-4,
            "vibrance<0 must reduce low-sat pixels: {reduced} vs {neutral}"
        );
    }
}
