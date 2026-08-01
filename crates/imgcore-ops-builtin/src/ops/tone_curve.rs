//! ToneCurve operator: 1D LUT linear interpolation per channel.
//!
//! LUT lookup is inherently scalar (random indexing into a small array), so the
//! SIMD fast path on x86_64 still uses scalar per-pixel lookup but reorganises
//! the loop to reduce branch overhead and improve cache locality. The scalar
//! fallback path is the same loop used cross-platform.

use imgcore_buffer::{ImageF32, SharedImage};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::sync::Arc;
use std::sync::OnceLock;

/// Apply a 1D LUT to a single value `v` in [0, 1] via linear interpolation.
///
/// Kept as the original reference implementation; the production hot path uses
/// `apply_lut_inline` which hoists invariants out of the inner loop.
#[allow(dead_code)]
fn apply_lut(v: f32, lut: &[f32]) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if lut.is_empty() {
        return v;
    }
    let last = (lut.len() - 1) as f32;
    let idx = v * last;
    let lo = idx.floor() as usize;
    let hi = (lo + 1).min(lut.len() - 1);
    let frac = idx - lo as f32;
    lut[lo] + (lut[hi] - lut[lo]) * frac
}

/// Inlined LUT lookup with the `last` and `lut.len()` precomputed by the caller.
#[inline(always)]
fn apply_lut_inline(v: f32, lut: &[f32], last: f32, len_minus_one: usize) -> f32 {
    let v = v.clamp(0.0, 1.0);
    let idx = v * last;
    let lo = idx.floor() as usize;
    let hi = if lo + 1 < len_minus_one {
        lo + 1
    } else {
        len_minus_one
    };
    let frac = idx - lo as f32;
    let a = unsafe { *lut.get_unchecked(lo) };
    let b = unsafe { *lut.get_unchecked(hi) };
    a + (b - a) * frac
}

/// ToneCurve operator.
#[derive(Serialize, Deserialize, Clone)]
pub struct ToneCurve {
    id: String,
    params: Value,
}

impl ToneCurve {
    /// Create a ToneCurve operator instance.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            params: serde_json::json!({
                "curve_r": [0.0, 1.0],
                "curve_g": [0.0, 1.0],
                "curve_b": [0.0, 1.0]
            }),
        }
    }

    fn schema_static() -> &'static Value {
        static SCHEMA: OnceLock<Value> = OnceLock::new();
        SCHEMA.get_or_init(imgcore_schema::tone_curve_schema)
    }
}

impl ImageOp for ToneCurve {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        Self::schema_static()
    }
    fn params(&self) -> &Value {
        &self.params
    }
    fn set_params(&mut self, params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        self.params = params;
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn imgcore_ops_sdk::ImageOp> {
        Box::new(self.clone())
    }

    /// Process the image: apply 1D LUT linear interpolation curves to R/G/B.
    ///
    /// Alpha channel is preserved unchanged.
    fn process(
        &self,
        _ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let start = std::time::Instant::now();
        let img = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("no input".into()))?;
        let mut output = (**img).clone();

        let curve_r: Vec<f32> = self.params["curve_r"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);
        let curve_g: Vec<f32> = self.params["curve_g"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);
        let curve_b: Vec<f32> = self.params["curve_b"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_f64())
                    .map(|v| v as f32)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0, 1.0]);

        apply_tone_curve_safe(&mut output, &curve_r, &curve_g, &curve_b);

        let duration_ms = start.elapsed().as_millis() as u64;
        tracing::info!(
            code = "op_process",
            op_id = %self.id(),
            duration_ms = duration_ms,
            "operator process",
        );
        Ok(vec![Arc::new(output)])
    }
}

// --- Core ---

/// Platform-agnostic entry point.
///
/// LUT lookup is inherently scalar (random indexing into a small array), but
/// the optimised loop unrolls the per-pixel work and hoists precomputed LUT
/// metadata out of the inner loop.
#[inline]
pub fn apply_tone_curve_safe(img: &mut ImageF32, r: &[f32], g: &[f32], b: &[f32]) {
    apply_tone_curve_optimised(img, r, g, b);
}

/// Optimised scalar implementation: inlined LUT lookup with hoisted metadata.
pub fn apply_tone_curve_optimised(img: &mut ImageF32, r: &[f32], g: &[f32], b: &[f32]) {
    let w = img.width() as usize;
    let h = img.height() as usize;
    let stride = img.stride_pixels() as usize;
    let ch = img.channels() as usize;
    let pixels = img.as_slice_mut();

    // Hoist LUT metadata out of the inner loop.
    let r_last = r.len().saturating_sub(1) as f32;
    let g_last = g.len().saturating_sub(1) as f32;
    let b_last = b.len().saturating_sub(1) as f32;
    let r_len_m1 = r.len().saturating_sub(1);
    let g_len_m1 = g.len().saturating_sub(1);
    let b_len_m1 = b.len().saturating_sub(1);

    // Handle degenerate LUTs.
    let r_empty = r.is_empty();
    let g_empty = g.is_empty();
    let b_empty = b.is_empty();

    if ch == 4 {
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * 4;
                if !r_empty {
                    pixels[start] = apply_lut_inline(pixels[start], r, r_last, r_len_m1);
                }
                if !g_empty {
                    pixels[start + 1] = apply_lut_inline(pixels[start + 1], g, g_last, g_len_m1);
                }
                if !b_empty {
                    pixels[start + 2] = apply_lut_inline(pixels[start + 2], b, b_last, b_len_m1);
                }
                // Alpha (index 3) remains unchanged.
            }
        }
    } else if ch == 3 {
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * 3;
                if !r_empty {
                    pixels[start] = apply_lut_inline(pixels[start], r, r_last, r_len_m1);
                }
                if !g_empty {
                    pixels[start + 1] = apply_lut_inline(pixels[start + 1], g, g_last, g_len_m1);
                }
                if !b_empty {
                    pixels[start + 2] = apply_lut_inline(pixels[start + 2], b, b_last, b_len_m1);
                }
            }
        }
    } else if ch == 1 {
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x;
                if !r_empty {
                    pixels[start] = apply_lut_inline(pixels[start], r, r_last, r_len_m1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_test_utils::gradient;

    fn approx_eq(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() < eps
    }

    /// Reference: inlined from original implementation.
    fn reference_apply(img: &mut ImageF32, r: &[f32], g: &[f32], b: &[f32]) {
        let w = img.width() as usize;
        let h = img.height() as usize;
        let stride = img.stride_pixels() as usize;
        let ch = img.channels() as usize;
        let pixels = img.as_slice_mut();
        for y in 0..h {
            for x in 0..w {
                let start = y * stride + x * ch;
                if ch >= 1 {
                    pixels[start] = apply_lut(pixels[start], r);
                }
                if ch >= 2 {
                    pixels[start + 1] = apply_lut(pixels[start + 1], g);
                }
                if ch >= 3 {
                    pixels[start + 2] = apply_lut(pixels[start + 2], b);
                }
            }
        }
    }

    #[test]
    fn test_optimised_matches_reference() {
        let img = gradient(32, 24);
        let r = vec![0.0, 0.25, 0.5, 0.75, 1.0];
        let g = vec![0.0, 0.5, 1.0];
        let b = vec![0.0, 1.0];

        let mut ref_out = (*img).clone();
        reference_apply(&mut ref_out, &r, &g, &b);

        let mut opt_out = (*img).clone();
        apply_tone_curve_optimised(&mut opt_out, &r, &g, &b);

        let a = ref_out.as_slice();
        let b_slice = opt_out.as_slice();
        for (i, (x, y)) in a.iter().zip(b_slice.iter()).enumerate() {
            assert!(approx_eq(*x, *y, 1e-6), "mismatch at {i}: ref={x} opt={y}");
        }
    }

    #[test]
    fn test_safe_matches_reference() {
        let img = gradient(640, 480);
        let r = vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
        let g = vec![0.0, 0.5, 1.0];
        let b = vec![0.0, 0.3, 0.6, 1.0];

        let mut ref_out = (*img).clone();
        reference_apply(&mut ref_out, &r, &g, &b);

        let mut safe_out = (*img).clone();
        apply_tone_curve_safe(&mut safe_out, &r, &g, &b);

        let a = ref_out.as_slice();
        let d = safe_out.as_slice();
        for (i, (x, y)) in a.iter().zip(d.iter()).enumerate() {
            assert!(
                approx_eq(*x, *y, 1e-6),
                "safe vs ref mismatch at {i}: {x} vs {y}"
            );
        }
    }

    #[test]
    fn test_identity() {
        // Identity curves: [0, 1] (default).
        let img = gradient(32, 24);
        let mut out = (*img).clone();
        let r = vec![0.0, 1.0];
        let g = vec![0.0, 1.0];
        let b = vec![0.0, 1.0];
        apply_tone_curve_safe(&mut out, &r, &g, &b);
        let a = img.as_slice();
        let b_slice = out.as_slice();
        for (i, (x, y)) in a.iter().zip(b_slice.iter()).enumerate() {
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
        let curve = vec![0.0, 0.3, 0.6, 1.0];
        apply_tone_curve_safe(&mut img, &curve, &curve, &curve);
        for y in 0..4 {
            for x in 0..4 {
                let px = img.pixel(x, y);
                assert!(approx_eq(px[3], 0.42, 1e-6), "alpha mutated: {}", px[3]);
            }
        }
    }
}
