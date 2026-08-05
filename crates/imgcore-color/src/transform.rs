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
    /// sRGB 为 lcms2 标准 profile；Display P3 / Rec2020 / Rec709 / ProPhoto RGB /
    /// Linear RGB 按标准白点与基色构造（见 `builtin_icc`）。`Lab` / `Custom`
    /// 无标准 RGB profile，回退到 sRGB。需要精确 profile 时推荐使用
    /// `transform()` 方法并传入明确 profile。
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
/// 使用 `OnceLock` 缓存每个标签序列化后的 ICC 字节。
/// sRGB 使用 lcms2 标准 `Profile::new_srgb()`；其余 RGB 广色域标签
/// （Display P3 / Rec2020 / Rec709 / ProPhoto / Linear RGB）通过
/// `Profile::new_rgb()` 按标准白点与基色（xy 色度）构造，gamma 曲线取
/// 该空间的常用近似值。`Lab`（非 RGB 显示空间）与 `Custom`（无标准
/// profile）回退到 sRGB，并记录说明。
fn builtin_icc(tag: ColorSpaceTag) -> ColorResult<Vec<u8>> {
    // 各标签一次初始化并缓存序列化结果
    static PROFILES: OnceLock<std::collections::HashMap<ColorSpaceTag, ColorResult<Vec<u8>>>> =
        OnceLock::new();
    let profiles = PROFILES.get_or_init(|| {
        use lcms2::CIExyY;
        let mut map = std::collections::HashMap::new();
        // 常用白点（xy 色度）
        let d65 = CIExyY {
            x: 0.3127,
            y: 0.3290,
            Y: 1.0,
        };
        let d50 = CIExyY {
            x: 0.3457,
            y: 0.3585,
            Y: 1.0,
        };
        let xy = |x: f64, y: f64| CIExyY { x, y, Y: 1.0 };
        let rgb_profile =
            |name: &str,
             white: CIExyY,
             primaries: (CIExyY, CIExyY, CIExyY),
             gamma: f64| {
                let curve = lcms2::ToneCurve::new(gamma);
                Profile::new_rgb(&white, &lcms2::CIExyYTRIPLE { Red: primaries.0, Green: primaries.1, Blue: primaries.2 }, &[&curve, &curve, &curve])
                    .map_err(|e| ColorError::Transform {
                        reason: format!("{name} profile creation: {e}"),
                    })
                    .and_then(|p| {
                        p.icc().map_err(|e| ColorError::Transform {
                            reason: format!("{name} ICC serialization: {e}"),
                        })
                    })
            };
        map.insert(
            ColorSpaceTag::Srgb,
            Profile::new_srgb().icc().map_err(|e| ColorError::Transform {
                reason: format!("sRGB ICC serialization: {e}"),
            }),
        );
        // Display P3（Apple）：D65 白点，P3 基色，sRGB 系 2.4 gamma
        map.insert(
            ColorSpaceTag::DisplayP3,
            rgb_profile(
                "Display P3",
                d65,
                (xy(0.680, 0.320), xy(0.265, 0.690), xy(0.150, 0.060)),
                2.4,
            ),
        );
        // ITU-R BT.2020：D65 白点，宽色域基色
        map.insert(
            ColorSpaceTag::Rec2020,
            rgb_profile(
                "Rec2020",
                d65,
                (xy(0.708, 0.292), xy(0.170, 0.797), xy(0.131, 0.046)),
                2.4,
            ),
        );
        // ITU-R BT.709（HDTV）：与 sRGB 同基色，2.2 gamma 近似
        map.insert(
            ColorSpaceTag::Rec709,
            rgb_profile(
                "Rec709",
                d65,
                (xy(0.64, 0.33), xy(0.30, 0.60), xy(0.15, 0.06)),
                2.2,
            ),
        );
        // ProPhoto RGB（ROMM）：D50 白点，宽色域基色，1.8 gamma
        map.insert(
            ColorSpaceTag::ProPhotoRgb,
            rgb_profile(
                "ProPhoto RGB",
                d50,
                (
                    xy(0.7347, 0.2653),
                    xy(0.1596, 0.8404),
                    xy(0.0366, 0.0001),
                ),
                1.8,
            ),
        );
        // 线性 RGB：sRGB 基色，gamma 1.0
        map.insert(
            ColorSpaceTag::LinearRgb,
            rgb_profile(
                "Linear RGB",
                d65,
                (xy(0.64, 0.33), xy(0.30, 0.60), xy(0.15, 0.06)),
                1.0,
            ),
        );
        // Lab / Custom 无标准 RGB profile：不入表，由下方 None 分支回退 sRGB
        map
    });
    match profiles.get(&tag) {
        Some(Ok(data)) => Ok(data.clone()),
        Some(Err(e)) => Err(ColorError::Transform {
            reason: e.to_string(),
        }),
        // Lab / Custom / 未来新增标签的兜底：回退 sRGB（与旧行为一致）
        None => builtin_icc(ColorSpaceTag::Srgb),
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

    /// F21 回归：不同 ColorSpaceTag 必须产生不同的内置 ICC profile，
    /// 而非全部回退到 sRGB。
    #[test]
    fn test_builtin_icc_profiles_differ_by_tag() {
        let srgb = builtin_icc(ColorSpaceTag::Srgb).expect("srgb profile");
        for tag in [
            ColorSpaceTag::DisplayP3,
            ColorSpaceTag::Rec2020,
            ColorSpaceTag::Rec709,
            ColorSpaceTag::ProPhotoRgb,
            ColorSpaceTag::LinearRgb,
        ] {
            let icc = builtin_icc(tag).expect("builtin profile should serialize");
            assert_ne!(
                icc, srgb,
                "builtin_icc({tag:?}) 不应与 sRGB 相同",
            );
            // 标准 ICC 头：大小字段与 "acsp" 签名
            assert_eq!(&icc[36..40], b"acsp", "invalid ICC signature for {tag:?}");
        }
    }

    /// 辅助：构造指定标签、指定像素值的图像并做内置转换。
    fn transform_pixel(
        from: ColorSpaceTag,
        to: ColorSpaceTag,
        rgb: [f32; 3],
    ) -> [f32; 3] {
        let mut img = ImageF32::new(1, 1, 4, from).unwrap();
        {
            let p = img.pixel_mut(0, 0);
            p[0] = rgb[0];
            p[1] = rgb[1];
            p[2] = rgb[2];
            p[3] = 1.0;
        }
        let shared = Arc::new(img);
        let out = IccTransform::transform_builtin(&shared, from, to, ColorIntent::Perceptual)
            .expect("builtin transform should succeed");
        let p = out.pixel(0, 0);
        [p[0], p[1], p[2]]
    }

    /// F21 回归：非 sRGB 标签必须产生真实色彩转换（非恒等）。
    /// 取 P3 色域内、sRGB 可表示的饱和色 (0.8, 0.5, 0.2)：
    /// 换算到 sRGB 约为 (0.84, 0.68, 0.44)，与输入（恒等）显著不同。
    #[test]
    fn test_transform_display_p3_to_srgb_is_not_identity() {
        let out = transform_pixel(ColorSpaceTag::DisplayP3, ColorSpaceTag::Srgb, [0.8, 0.5, 0.2]);
        // 与恒等（=输入）显著不同：至少两个通道差异 > 0.05
        let input = [0.8, 0.5, 0.2];
        let mut max_diff = 0.0f32;
        for c in 0..3 {
            max_diff = max_diff.max((out[c] - input[c]).abs());
        }
        assert!(
            max_diff > 0.05,
            "P3→sRGB 与恒等差异过小: max diff = {max_diff:.4}, out={out:?}"
        );
        // 值域内且方向合理：P3 基色比 sRGB 更饱和，红通道编码值升高
        assert!(out[0] > input[0], "red channel: {:.4}", out[0]);
        assert!(out[0] < 0.95, "red channel: {:.4}", out[0]);
        for v in out {
            assert!((0.0..=1.0).contains(&v), "out of range: {v}");
        }
    }

    /// Rec2020 绿色基色比 sRGB 更饱和（纯绿在 sRGB 色域外、会被裁剪），
    /// 取色域内低饱和色验证真实转换：输入 (0.35, 0.30, 0.25) 换算到
    /// sRGB 约为 (0.35, 0.25, 0.18)，蓝/绿通道与输入差异显著。
    #[test]
    fn test_transform_rec2020_to_srgb_is_not_identity() {
        let out = transform_pixel(ColorSpaceTag::Rec2020, ColorSpaceTag::Srgb, [0.35, 0.30, 0.25]);
        let input = [0.35, 0.30, 0.25];
        let mut max_diff = 0.0f32;
        for c in 0..3 {
            max_diff = max_diff.max((out[c] - input[c]).abs());
        }
        assert!(
            max_diff > 0.02,
            "Rec2020→sRGB 与恒等差异过小: max diff = {max_diff:.4}, out={out:?}"
        );
        // 方向合理：sRGB 色域比 Rec2020 窄，输出整体压缩（各通道编码值下降）
        for c in 0..3 {
            assert!(
                out[c] <= input[c] + 1e-4,
                "通道 {c} 应被压缩: out={:.4} in={:.4}",
                out[c],
                input[c]
            );
        }
        for v in out {
            assert!((0.0..=1.0).contains(&v), "out of range: {v}");
        }
    }

    /// 线性 RGB → sRGB：0.5 的线性灰应映射到 ~0.735 的 sRGB 编码值（伽马生效）。
    #[test]
    fn test_transform_linear_to_srgb_gamma_applies() {
        let out = transform_pixel(ColorSpaceTag::LinearRgb, ColorSpaceTag::Srgb, [0.5, 0.5, 0.5]);
        for c in 0..3 {
            assert!(
                (out[c] - 0.735).abs() < 0.06,
                "线性 0.5 → sRGB 通道 {c}: {:.4}（期望 ≈0.735）",
                out[c]
            );
            assert!(
                (out[c] - 0.5).abs() > 0.1,
                "线性→sRGB 不应是恒等: ch {c} = {:.4}",
                out[c]
            );
        }
    }
}
