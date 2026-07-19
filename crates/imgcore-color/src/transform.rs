#![allow(clippy::all)]
use crate::{ColorError, ColorResult};
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use lcms2::{Intent, PixelFormat, Profile, Transform as CmsTransform};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// ICC profile 间的 32 位浮点色彩转换器。
///
/// 使用 lcms2 引擎在源 ICC profile 与目标 ICC profile 之间进行
/// 高精度浮点色彩空间转换。支持四种 rendering intent。
#[derive(Serialize, Deserialize)]
pub struct IccTransform;

impl IccTransform {
    /// 在 `src_icc` → `dst_icc` 间转换整张图。
    ///
    /// 输入图像以 `SharedImage`（`Arc<ImageF32>`）传入，内部会 deep-clone
    /// 像素数据以避免修改原始图像。转换后的图像携带 `dst_icc` 作为其 ICC profile。
    ///
    /// # Errors
    /// - 如果 `src_icc` 或 `dst_icc` 无法解析为有效的 ICC profile，返回
    ///   [`ColorError::InvalidProfile`]。
    /// - 如果 lcms2 无法创建 transform（例如 profile 方向不匹配），返回
    ///   [`ColorError::Transform`]。
    pub fn transform(
        img: &SharedImage,
        src_icc: &[u8],
        dst_icc: &[u8],
        intent: ColorIntent,
    ) -> ColorResult<ImageF32> {
        let src = Profile::new_icc(src_icc).map_err(|e| ColorError::InvalidProfile {
            name: "src".into(),
            reason: e.to_string(),
        })?;
        let dst = Profile::new_icc(dst_icc).map_err(|e| ColorError::InvalidProfile {
            name: "dst".into(),
            reason: e.to_string(),
        })?;

        let cms_intent = match intent {
            ColorIntent::Perceptual => Intent::Perceptual,
            ColorIntent::RelativeColorimetric => Intent::RelativeColorimetric,
            ColorIntent::Saturation => Intent::Saturation,
            ColorIntent::AbsoluteColorimetric => Intent::AbsoluteColorimetric,
        };

        let t = CmsTransform::<[f32; 4], [f32; 4]>::new(
            &src,
            PixelFormat::RGBA_FLT,
            &dst,
            PixelFormat::RGBA_FLT,
            cms_intent,
        )
        .map_err(|e| ColorError::Transform {
            reason: e.to_string(),
        })?;

        let mut out = (**img).clone();
        for y in 0..out.height() {
            for x in 0..out.width() {
                let p = out.pixel_mut(x, y);
                let mut rgba = [p[0], p[1], p[2], p[3]];
                // from_mut 确保 PixelFormat 被推断为 [f32; 4]（16 bytes），而非 f32（4 bytes）
                t.transform_in_place(std::slice::from_mut(&mut rgba));
                p[0] = rgba[0].clamp(0.0, 1.0);
                p[1] = rgba[1].clamp(0.0, 1.0);
                p[2] = rgba[2].clamp(0.0, 1.0);
                p[3] = rgba[3];
            }
        }
        out.set_icc_profile(imgcore_buffer::IccProfile::from_bytes(
            ColorSpaceTag::Custom,
            dst_icc.to_vec(),
        ));
        Ok(out)
    }

    /// 使用内置 ICC profile 作为源/目标的便捷转换方法。
    ///
    /// 内部调用 `transform()`，使用与 `from` 和 `to` 关联的内置 ICC profile。
    /// 目前仅 sRGB profile 真实嵌入；其余 `ColorSpaceTag` 亦回退到 sRGB profile，
    /// 实际场景中推荐使用 `transform()` 方法并传入明确 profile。
    ///
    /// # Errors
    /// 同 [`IccTransform::transform`]。
    pub fn transform_builtin(
        img: &SharedImage,
        from: ColorSpaceTag,
        to: ColorSpaceTag,
        intent: ColorIntent,
    ) -> ColorResult<ImageF32> {
        let src_icc = builtin_icc(from)?;
        let dst_icc = builtin_icc(to)?;
        Self::transform(img, &src_icc, &dst_icc, intent)
    }
}

/// ICC 色彩转换的 rendering intent（色域映射意图）。
///
/// 定义源色彩到目标色彩空间的映射方式，影响色域外颜色的处理策略。
/// 序列化时使用 `snake_case` 命名。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorIntent {
    /// 感知意图：保持视觉上自然的色彩关系，压缩整个色域以适配目标空间。
    Perceptual,
    /// 相对色度意图：将源白点映射到目标白点，保留色域内的颜色，溢出部分裁剪。
    RelativeColorimetric,
    /// 饱和度意图：优先保持色彩的鲜艳度而非颜色准确性。
    Saturation,
    /// 绝对色度意图：保留源白点，同时映射色域内颜色，适合打样模拟。
    AbsoluteColorimetric,
}

/// 获取与色彩空间标签关联的内置 ICC profile 字节。
///
/// 使用 `OnceLock` 实现单次初始化，首次调用时通过 lcms2 的 `Profile::new_srgb()`
/// 生成标准 sRGB ICC profile 并缓存。目前所有 `ColorSpaceTag` 均返回同一
/// sRGB profile；未来可在本函数中按标签分派不同的内置 profile。
fn builtin_icc(_tag: ColorSpaceTag) -> ColorResult<Vec<u8>> {
    static SRGB_ICC: OnceLock<ColorResult<Vec<u8>>> = OnceLock::new();
    let cached = SRGB_ICC.get_or_init(|| {
        Profile::new_srgb()
            .icc()
            .map_err(|e| ColorError::Transform {
                reason: format!("sRGB ICC serialization: {e}"),
            })
    });
    match cached {
        Ok(data) => Ok(data.clone()),
        Err(ColorError::Transform { reason }) => Err(ColorError::Transform {
            reason: reason.clone(),
        }),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_buffer::{ColorSpaceTag, ImageF32};
    use std::sync::Arc;

    /// 内置 sRGB → sRGB 转换应为近恒等变换（使用真实 ICC profile）。
    #[test]
    fn test_icctransform_builtin_identity() {
        let img = ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap();
        let shared = Arc::new(img);
        let out = IccTransform::transform_builtin(
            &shared,
            ColorSpaceTag::Srgb,
            ColorSpaceTag::Srgb,
            ColorIntent::Perceptual,
        )
        .expect("builtin identity transform should succeed with real ICC profile");

        // identity conversion should produce near-identical results
        for y in 0..out.height() {
            for x in 0..out.width() {
                let p = out.pixel(x, y);
                let sp = shared.pixel(x, y);
                for c in 0..4.min(shared.channels() as usize) {
                    assert!(
                        (p[c] - sp[c]).abs() < 0.01,
                        "identity conversion mismatch at ({x},{y}) ch {c}: {:.6} vs {:.6}",
                        p[c],
                        sp[c]
                    );
                }
            }
        }
    }
}
