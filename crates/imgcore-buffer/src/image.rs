use crate::aligned::AlignedVec;
use crate::color_space::ColorSpaceTag;
use crate::errors::{ImageError, ImageResult};
use crate::icc::IccProfile;
use crate::orientation::{Orientation, PremultipliedAlpha};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const ROW_ALIGNMENT_BYTES: usize = 64;

/// 全局单调递增的 image_id。
static IMAGE_ID_GEN: AtomicU64 = AtomicU64::new(1);

/// 唯一的图像标识符,由全局单调递增的计数器生成。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ImageId(pub u64);

impl ImageId {
    /// 生成一个新的唯一 `ImageId`(全局单调递增)。
    pub fn fresh() -> Self {
        Self(IMAGE_ID_GEN.fetch_add(1, Ordering::Relaxed))
    }
}

/// 32 位浮点像素图像数据,支持行对齐和多种色彩空间。
///
/// 内部使用 `AlignedVec<f32>` 存储像素,每行末尾填充至对齐边界。
/// 包含完整的元数据:尺寸、通道数、色彩空间、ICC profile、EXIF 方向、预乘 Alpha 状态
/// 和可选的 GainMap HDR 元数据。
#[derive(Debug, Clone)]
pub struct ImageF32 {
    width: u32,
    height: u32,
    stride_pixels: u32, // pixels per row(含行 padding)
    stride_bytes: u32,  // stride_pixels * sizeof(f32) (bytes per row including padding)
    channels: u8,
    color_space: ColorSpaceTag,
    icc: Option<IccProfile>,
    orientation: Orientation,
    premultiplied: PremultipliedAlpha,
    image_id: ImageId,
    pixels: AlignedVec<f32>,
    /// 可选的 GainMap HDR 元数据图像。
    gain_map: Option<SharedImage>,
}

impl ImageF32 {
    /// 创建一个指定尺寸、通道数和色彩空间的零填充图像。
    ///
    /// 像素数据按 64 字节行对齐,所有像素初始化为 0.0。
    ///
    /// # Errors
    /// 如果 `width` 或 `height` 为 0,返回 `ImageError::ZeroDimension`。
    /// 如果 `channels` 不是 1、3 或 4,返回 `ImageError::ColorspaceError`。
    pub fn new(
        width: u32,
        height: u32,
        channels: u8,
        color_space: ColorSpaceTag,
    ) -> ImageResult<Self> {
        Self::with_color_space_and_icc(width, height, channels, color_space, None)
    }

    /// 创建指定尺寸、通道数、色彩空间和 ICC profile 的零填充图像。
    ///
    /// 如果提供的 ICC profile 非空且其 `tag` 与 `color_space` 不一致(且不为 `Custom`),
    /// 则返回错误。
    ///
    /// # Errors
    /// 如果 `width` 或 `height` 为 0,返回 `ImageError::ZeroDimension`。
    /// 如果 `channels` 不是 1、3 或 4,返回 `ImageError::ColorspaceError`。
    /// 如果 ICC tag 与色彩空间不一致,返回 `ImageError::ColorspaceError`。
    pub fn with_color_space_and_icc(
        width: u32,
        height: u32,
        channels: u8,
        color_space: ColorSpaceTag,
        icc: Option<IccProfile>,
    ) -> ImageResult<Self> {
        if width == 0 || height == 0 {
            return Err(ImageError::ZeroDimension);
        }
        if !matches!(channels, 1 | 3 | 4) {
            return Err(ImageError::ColorspaceError(format!(
                "channels must be 1, 3, or 4, got {channels}"
            )));
        }
        if let Some(icc) = &icc {
            if !icc.is_empty() && icc.tag != color_space && icc.tag != ColorSpaceTag::Custom {
                return Err(ImageError::ColorspaceError(format!(
                    "ICC tag {} 与 image color_space {} 不一致",
                    icc.tag, color_space
                )));
            }
        }

        let pixel_size = std::mem::size_of::<f32>();
        let row_data_bytes = (width as usize) * (channels as usize) * pixel_size;
        let stride_bytes = row_data_bytes.div_ceil(ROW_ALIGNMENT_BYTES) * ROW_ALIGNMENT_BYTES;
        let stride_pixels = stride_bytes / pixel_size;
        let total = stride_pixels * height as usize;

        let pixels = AlignedVec::<f32>::with_capacity_zeroed(total, ROW_ALIGNMENT_BYTES)?;

        Ok(Self {
            width,
            height,
            stride_pixels: stride_pixels as u32,
            stride_bytes: stride_bytes as u32,
            channels,
            color_space,
            icc,
            orientation: Orientation::default(),
            premultiplied: PremultipliedAlpha::default(),
            image_id: ImageId::fresh(),
            pixels,
            gain_map: None,
        })
    }

    /// 从已有的 `AlignedVec<f32>` 创建图像,替换内部像素缓冲区。
    ///
    /// 调用此方法前需要确保 `pixels` 的长度与计算出的步幅一致(包含行填充)。
    ///
    /// # Errors
    /// 如果 `pixels.len()` 与 `stride_pixels * height` 不匹配,
    /// 返回 `ImageError::PixelDataLengthMismatch`。
    pub fn from_aligned(
        width: u32,
        height: u32,
        channels: u8,
        pixels: AlignedVec<f32>,
        color_space: ColorSpaceTag,
    ) -> ImageResult<Self> {
        Self::with_color_space_and_icc(width, height, channels, color_space, None).and_then(
            |mut img| {
                let stride_pixels = img.stride_pixels;
                if pixels.len() != (stride_pixels as usize) * (height as usize) {
                    return Err(ImageError::PixelDataLengthMismatch {
                        actual: pixels.len(),
                        expected: (stride_pixels as usize) * (height as usize),
                    });
                }
                img.pixels = pixels;
                Ok(img)
            },
        )
    }

    // --- Getter ---
    /// 返回图像宽度(像素)。
    pub fn width(&self) -> u32 {
        self.width
    }
    /// 返回图像高度(像素)。
    pub fn height(&self) -> u32 {
        self.height
    }
    /// 返回图像通道数(1、3 或 4)。
    pub fn channels(&self) -> u8 {
        self.channels
    }
    /// 返回像素总数(width * height)。
    pub fn pixel_count(&self) -> usize {
        (self.width as usize) * (self.height as usize)
    }
    /// 返回每行的像素步幅(含行填充)。
    pub fn stride_pixels(&self) -> u32 {
        self.stride_pixels
    }
    /// 返回每行的字节步幅(含行填充)。
    pub fn stride_bytes(&self) -> u32 {
        self.stride_bytes
    }
    /// 返回色彩空间标签。
    pub fn color_space(&self) -> ColorSpaceTag {
        self.color_space
    }
    /// 返回 ICC profile 的引用(如果有)。
    pub fn icc_profile(&self) -> Option<&IccProfile> {
        self.icc.as_ref()
    }
    /// 返回 EXIF 方向。
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }
    /// 返回预乘 Alpha 状态。
    pub fn premultiplied_alpha(&self) -> PremultipliedAlpha {
        self.premultiplied
    }
    /// 返回图像的唯一标识符。
    pub fn image_id(&self) -> ImageId {
        self.image_id
    }
    /// 返回底层像素缓冲区中元素的总数(stride_pixels * height)。
    pub fn len(&self) -> usize {
        self.pixels.len()
    }
    /// 如果图像没有像素数据,返回 `true`。
    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    // --- Mutator ---
    /// 设置 EXIF 方向。
    pub fn set_orientation(&mut self, o: Orientation) {
        self.orientation = o;
    }
    /// 设置预乘 Alpha 状态。
    pub fn set_premultiplied_alpha(&mut self, p: PremultipliedAlpha) {
        self.premultiplied = p;
    }
    /// 设置 ICC profile。
    pub fn set_icc_profile(&mut self, icc: IccProfile) {
        self.icc = Some(icc);
    }
    /// 返回 GainMap HDR 元数据图像的引用(如果有)。
    pub fn gain_map(&self) -> Option<&SharedImage> {
        self.gain_map.as_ref()
    }
    /// 设置 GainMap HDR 元数据图像。
    pub fn set_gain_map(&mut self, gm: SharedImage) {
        self.gain_map = Some(gm);
    }

    // --- Pixel access ---
    /// 将底层像素缓冲区作为不可变切片返回。
    pub fn as_slice(&self) -> &[f32] {
        self.pixels.as_slice()
    }
    /// 将底层像素缓冲区作为可变切片返回。
    pub fn as_slice_mut(&mut self) -> &mut [f32] {
        self.pixels.as_slice_mut()
    }

    /// 返回指定像素位置 (x, y) 的通道切片引用。
    ///
    /// # Panics
    /// 如果坐标超出图像范围或计算出的索引越界,会 panic。
    pub fn pixel(&self, x: u32, y: u32) -> &[f32] {
        let x = x as usize;
        let y = y as usize;
        let stride = self.stride_pixels as usize;
        let ch = self.channels as usize;
        let start = y * stride + x * ch;
        &self.pixels.as_slice()[start..start + ch]
    }

    /// 返回指定像素位置 (x, y) 的可变通道切片引用。
    ///
    /// # Panics
    /// 如果坐标超出图像范围或计算出的索引越界,会 panic。
    pub fn pixel_mut(&mut self, x: u32, y: u32) -> &mut [f32] {
        let x = x as usize;
        let y = y as usize;
        let stride = self.stride_pixels as usize;
        let ch = self.channels as usize;
        let start = y * stride + x * ch;
        &mut self.pixels.as_slice_mut()[start..start + ch]
    }
}

// --- Serde ---
// AlignedVec<f32> does not implement Serialize/Deserialize, so we implement
// Serialize/Deserialize manually for ImageF32, serializing pixels as &[f32].
impl Serialize for ImageF32 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("ImageF32", 12)?;
        state.serialize_field("width", &self.width)?;
        state.serialize_field("height", &self.height)?;
        state.serialize_field("stride_pixels", &self.stride_pixels)?;
        state.serialize_field("stride_bytes", &self.stride_bytes)?;
        state.serialize_field("channels", &self.channels)?;
        state.serialize_field("color_space", &self.color_space)?;
        state.serialize_field("icc", &self.icc)?;
        state.serialize_field("orientation", &self.orientation)?;
        state.serialize_field("premultiplied", &self.premultiplied)?;
        state.serialize_field("image_id", &self.image_id)?;
        state.serialize_field("pixels", self.pixels.as_slice())?;
        state.serialize_field("gain_map", &self.gain_map.as_ref().map(|gm| gm.as_ref()))?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for ImageF32 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        enum Field {
            Width,
            Height,
            StridePixels,
            StrideBytes,
            Channels,
            ColorSpace,
            Icc,
            Orientation,
            Premultiplied,
            ImageId,
            Pixels,
            GainMap,
        }

        impl<'de> serde::Deserialize<'de> for Field {
            fn deserialize<D: serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Field, D::Error> {
                struct FieldVisitor;
                impl<'de> serde::de::Visitor<'de> for FieldVisitor {
                    type Value = Field;
                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str("`ImageF32` field identifier")
                    }
                    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Field, E> {
                        match value {
                            "width" => Ok(Field::Width),
                            "height" => Ok(Field::Height),
                            "stride_pixels" => Ok(Field::StridePixels),
                            "stride_bytes" => Ok(Field::StrideBytes),
                            "channels" => Ok(Field::Channels),
                            "color_space" => Ok(Field::ColorSpace),
                            "icc" => Ok(Field::Icc),
                            "orientation" => Ok(Field::Orientation),
                            "premultiplied" => Ok(Field::Premultiplied),
                            "image_id" => Ok(Field::ImageId),
                            "pixels" => Ok(Field::Pixels),
                            "gain_map" => Ok(Field::GainMap),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(FieldVisitor)
            }
        }

        const FIELDS: &[&str] = &[
            "width",
            "height",
            "stride_pixels",
            "stride_bytes",
            "channels",
            "color_space",
            "icc",
            "orientation",
            "premultiplied",
            "image_id",
            "pixels",
            "gain_map",
        ];

        struct ImageF32Visitor;

        impl<'de> serde::de::Visitor<'de> for ImageF32Visitor {
            type Value = ImageF32;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("struct ImageF32")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<ImageF32, V::Error> {
                use serde::de::Error as SerdeError;

                let mut width = None;
                let mut height = None;
                let mut stride_pixels = None;
                let mut stride_bytes = None;
                let mut channels = None;
                let mut color_space = None;
                let mut icc: Option<Option<IccProfile>> = None;
                let mut orientation = None;
                let mut premultiplied = None;
                let mut image_id = None;
                let mut gain_map = None::<Option<ImageF32>>;
                let mut pixels = None::<Vec<f32>>;

                while let Some(key) = map.next_key()? {
                    match key {
                        Field::Width => {
                            width = Some(map.next_value()?);
                        }
                        Field::Height => {
                            height = Some(map.next_value()?);
                        }
                        Field::StridePixels => {
                            stride_pixels = Some(map.next_value()?);
                        }
                        Field::StrideBytes => {
                            stride_bytes = Some(map.next_value()?);
                        }
                        Field::Channels => {
                            channels = Some(map.next_value()?);
                        }
                        Field::ColorSpace => {
                            color_space = Some(map.next_value()?);
                        }
                        Field::Icc => {
                            icc = Some(map.next_value()?);
                        }
                        Field::Orientation => {
                            orientation = Some(map.next_value()?);
                        }
                        Field::Premultiplied => {
                            premultiplied = Some(map.next_value()?);
                        }
                        Field::ImageId => {
                            image_id = Some(map.next_value()?);
                        }
                        Field::GainMap => {
                            gain_map = Some(map.next_value()?);
                        }
                        Field::Pixels => {
                            pixels = Some(map.next_value()?);
                        }
                    }
                }

                let width = width.ok_or_else(|| SerdeError::missing_field("width"))?;
                let height = height.ok_or_else(|| SerdeError::missing_field("height"))?;
                let stride_pixels =
                    stride_pixels.ok_or_else(|| SerdeError::missing_field("stride_pixels"))?;
                let stride_bytes =
                    stride_bytes.ok_or_else(|| SerdeError::missing_field("stride_bytes"))?;
                let channels = channels.ok_or_else(|| SerdeError::missing_field("channels"))?;
                let color_space =
                    color_space.ok_or_else(|| SerdeError::missing_field("color_space"))?;
                let icc = icc.unwrap_or(None);
                let orientation = orientation.unwrap_or_default();
                let premultiplied = premultiplied.unwrap_or_default();
                let image_id = image_id.ok_or_else(|| SerdeError::missing_field("image_id"))?;
                let gain_map = gain_map.unwrap_or(None).map(Arc::new);
                let pixels_vec = pixels.ok_or_else(|| SerdeError::missing_field("pixels"))?;

                // Reconstruct AlignedVec with 64-byte alignment
                let mut aligned_pixels =
                    AlignedVec::<f32>::with_capacity_zeroed(pixels_vec.len(), ROW_ALIGNMENT_BYTES)
                        .map_err(SerdeError::custom)?;
                aligned_pixels.as_slice_mut().copy_from_slice(&pixels_vec);

                Ok(ImageF32 {
                    width,
                    height,
                    stride_pixels,
                    stride_bytes,
                    channels,
                    color_space,
                    icc,
                    orientation,
                    premultiplied,
                    image_id,
                    pixels: aligned_pixels,
                    gain_map,
                })
            }
        }

        deserializer.deserialize_struct("ImageF32", FIELDS, ImageF32Visitor)
    }
}

/// 线程安全的共享图像所有权类型(引用计数)。
pub type SharedImage = Arc<ImageF32>;

/// Copy-on-Write:如果 Arc 强引用计数 == 1,复用底层缓冲区;
/// 否则克隆一份新像素数据(深拷贝),保留所有元数据。
pub fn cow_clone_for_write(this: &SharedImage) -> ImageResult<SharedImage> {
    if Arc::strong_count(this) == 1 {
        return Ok(Arc::clone(this));
    }
    let mut new_img = ImageF32::with_color_space_and_icc(
        this.width,
        this.height,
        this.channels,
        this.color_space,
        this.icc.clone(),
    )?;
    new_img.as_slice_mut().copy_from_slice(this.as_slice());
    new_img.set_orientation(this.orientation);
    new_img.set_premultiplied_alpha(this.premultiplied);
    new_img.gain_map = this.gain_map.clone();
    Ok(Arc::new(new_img))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_creates_zeroed() {
        let img = ImageF32::new(10, 5, 4, ColorSpaceTag::LinearRgb).unwrap();
        assert_eq!(img.width(), 10);
        assert_eq!(img.height(), 5);
        assert_eq!(img.channels(), 4);
        assert!(img.as_slice().iter().all(|&x| x == 0.0));
    }

    #[test]
    fn gain_map_preserved_in_cow() {
        // Create a base image and a gain map image.
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
        let gm = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
        img.set_gain_map(Arc::clone(&gm));

        // Wrap in Arc and perform COW clone.
        let shared = Arc::new(img);
        let cow = cow_clone_for_write(&shared).unwrap();

        // Gain map must be preserved.
        assert!(cow.gain_map().is_some());
        // Ensure it's the same underlying ImageF32 (same image_id).
        assert_eq!(
            cow.gain_map().unwrap().image_id(),
            gm.image_id(),
            "gain_map image_id should match the original"
        );
    }
}
