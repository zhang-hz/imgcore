# imgcore-io：编解码与文件 I/O

## 概述

`imgcore-io` 是 PhotoPipeline 的图像编解码和文件 I/O 模块。它提供了统一的接口来读取和写入各种图像格式——包括 JPEG、PNG、TIFF 以及多种相机 RAW 格式——并以 `ImageBuffer` 作为内部交换格式。

该模块的设计核心是 **Decoder/Encoder trait 抽象**——所有编解码器实现相同的 trait 接口，使得上层模块无需关心具体格式差异。这为将来添加新的格式支持（如 AVIF、QOI、JPEG XL）提供了清晰的扩展点。

## 架构设计

### 核心架构

```mermaid
flowchart TD
    subgraph "客户端"
        DAG[imgcore-dag]
        THUMB[imgcore-thumb]
        EXPORT[导出功能]
    end

    subgraph "imgcore-io"
        FM[格式管理器<br/>FormatManager]
        DEC[Decoder trait]
        ENC[Encoder trait]
        CI[代码信息<br/>CodecInfo]
    end

    subgraph "内置编解码器"
        JPEG[JPEG 解码/编码]
        PNG[PNG 解码/编码]
        TIFF[TIFF 解码/编码]
        RAW[RAW 解码<br/>libraw 封装]
        AVIF_IMP[AVIF 解码/编码]
    end

    DAG --> FM
    THUMB --> FM
    EXPORT --> FM
    FM --> DEC
    FM --> ENC

    DEC --> JPEG
    DEC --> PNG
    DEC --> TIFF
    DEC --> RAW
    DEC --> AVIF_IMP

    ENC --> JPEG
    ENC --> PNG
    ENC --> TIFF
    ENC --> AVIF_IMP
```

### FormatManager

`FormatManager` 是模块的入口点，负责注册和查找编解码器：

```rust
pub struct FormatManager {
    decoders: HashMap<ImageFormat, Box<dyn DecoderFactory>>,
    encoders: HashMap<ImageFormat, Box<dyn EncoderFactory>>,
    format_info: HashMap<ImageFormat, FormatInfo>,
}

impl FormatManager {
    /// 创建默认实例，注册所有内置编解码器
    pub fn new() -> Self;

    /// 注册自定义解码器（供插件使用）
    pub fn register_decoder(&mut self, format: ImageFormat, factory: Box<dyn DecoderFactory>);

    /// 注册自定义编码器（供插件使用）
    pub fn register_encoder(&mut self, format: ImageFormat, factory: Box<dyn EncoderFactory>);

    /// 根据文件扩展名猜测格式
    pub fn guess_format(&self, path: &Path) -> Option<ImageFormat>;

    /// 根据格式创建解码器
    pub fn create_decoder(&self, format: ImageFormat) -> Result<Box<dyn Decoder>, IoError>;

    /// 根据格式创建编码器
    pub fn create_encoder(&self, format: ImageFormat) -> Result<Box<dyn Encoder>, IoError>;
}
```

## 格式枚举

`ImageFormat` 标识了支持的图像格式：

```rust
pub enum ImageFormat {
    Jpeg,
    Png,
    Tiff,
    WebP,
    Bmp,
    Gif,
    Avif,
    Heic,
    Jxl,       // JPEG XL
    Raw(RawFormat),  // 相机 RAW 格式
}

pub enum RawFormat {
    Cr2,    // Canon
    Nef,    // Nikon
    Arw,    // Sony
    Dng,    // Adobe DNG
    Raf,    // Fujifilm
    Orf,    // Olympus
    Rw2,    // Panasonic
    Pef,    // Pentax
    X3f,    // Sigma/Foveon
    Gpr,    // GoPro
}
```

## Decoder Trait

所有解码操作遵循统一的 `Decoder` trait：

```rust
#[async_trait]
pub trait Decoder: Send + Sync {
    /// 返回此解码器支持的文件格式
    fn format(&self) -> ImageFormat;

    /// 读取文件头，确认格式是否匹配而不完全解码
    fn probe(&mut self, reader: &mut dyn Read) -> Result<bool, IoError>;

    /// 打开文件并解析元数据（EXIF、ICC 配置等）
    fn open(&mut self) -> Result<ImageInfo, IoError>;

    /// 解码完整图像到 ImageBuffer
    fn decode(&mut self) -> Result<ImageBuffer, IoError>;

    /// 解码到指定尺寸（降采样读取，适用于缩略图）
    fn decode_resized(&mut self, max_dim: u32) -> Result<ImageBuffer, IoError>;

    /// 仅解码图像元数据（快速路径，不解码像素）
    fn read_metadata(&mut self) -> Result<ImageInfo, IoError>;

    /// 解码特定区域的图像数据（ROI 解码）
    fn decode_region(&mut self, rect: Rect) -> Result<ImageBuffer, IoError>;

    /// 获取缩略图（内嵌的缩略图，如果有）
    fn embedded_thumbnail(&mut self) -> Option<ImageBuffer>;

    /// 返回解码进度（0.0 - 1.0）
    fn progress(&self) -> f32;

    /// 设置解码参数
    fn set_param(&mut self, key: &str, value: DecodeParam) -> Result<(), IoError>;
}
```

`DecodeParam` 允许调用者自定义解码行为：

```rust
pub enum DecodeParam {
    /// 输出色彩空间
    OutputColorSpace(ColorSpace),
    /// 输出位深度
    OutputBitDepth(u8),
    /// 是否启用去马赛克
    Demosaic(bool),
    /// 去马赛克算法
    DemosaicAlgorithm(String),
    /// 是否启用镜头校正
    LensCorrection(bool),
    /// 是否启用降噪
    NoiseReduction(bool),
    /// 白平衡设置
    WhiteBalance(WhiteBalanceMode),
    /// 局部区域
    Region(Rect),
    /// 最大解码尺寸
    MaxDimension(u32),
}
```

### DecoderFactory

每个格式提供一个工厂，用于创建解码器实例：

```rust
pub trait DecoderFactory: Send + Sync {
    fn create(&self, reader: Box<dyn Read + Send>) -> Box<dyn Decoder>;
    fn format(&self) -> ImageFormat;
}
```

### 解码流程（以 RAW 为例）

```mermaid
sequenceDiagram
    participant C as 客户端
    participant FM as FormatManager
    participant DEC as RAW Decoder
    participant LR as libraw
    participant BUF as ImageBuffer

    C->>FM: guess_format("photo.cr2")
    FM-->>C: ImageFormat::Raw(Cr2)
    C->>FM: create_decoder(...)
    FM->>DEC: new(reader)
    FM-->>C: Box<dyn Decoder>

    C->>DEC: probe()
    DEC->>DEC: 读取文件头
    DEC-->>C: true

    C->>DEC: open()
    DEC->>LR: libraw_open()
    LR-->>DEC: 原始元数据
    DEC-->>C: ImageInfo

    C->>DEC: set_param(OutputColorSpace, LinearSrgb)
    C->>DEC: set_param(Demosaic, true)
    C->>DEC: set_param(LensCorrection, true)

    C->>DEC: decode()
    DEC->>LR: libraw_unpack()
    LR-->>DEC: Bayer 数据
    DEC->>LR: libraw_dcraw_process()
    LR-->>DEC: 去马赛克后数据
    DEC->>BUF: 转换为 ImageBuffer
    DEC-->>C: ImageBuffer

    C->>DEC: read_metadata()
    DEC->>LR: 解析 EXIF/MAKERNOTES
    DEC-->>C: 完整 ImageInfo（含 GPS、镜头等）
```

## Encoder Trait

```rust
pub trait Encoder: Send + Sync {
    /// 返回此编码器支持的文件格式
    fn format(&self) -> ImageFormat;

    /// 设置编码质量参数（支持链式调用）
    fn quality(&mut self, q: u8) -> &mut Self;

    /// 设置编码参数
    fn set_param(&mut self, key: &str, value: EncodeParam) -> Result<(), IoError>;

    /// 写入元数据（EXIF、XMP、ICC 配置）
    fn set_metadata(&mut self, metadata: &ImageMetadata);

    /// 编码并写入目标
    fn encode(&mut self, buffer: &ImageBuffer, writer: &mut dyn Write) -> Result<(), IoError>;

    /// 估计编码后的文件大小（不实际写入）
    fn estimate_size(&self, buffer: &ImageBuffer) -> Result<u64, IoError>;
}
```

`EncodeParam` 提供了格式特定的编码控制：

```rust
pub enum EncodeParam {
    /// JPEG/WebP 压缩质量（1-100）
    JpegQuality(u8),
    /// PNG 压缩级别（0-9，0=无压缩）
    PngCompression(u8),
    /// TIFF 压缩算法
    TiffCompression(TiffCompression),
    /// 是否保存为逐行/渐进
    Progressive(bool),
    /// 色彩空间（编码前转换）
    ColorSpace(ColorSpace),
    /// 位深度
    BitDepth(u8),
    /// 是否嵌入 ICC 配置
    EmbedIcc(bool),
    /// XMP 元数据
    XmpData(String),
    /// EXIF 元数据
    ExifData(ExifData),
}
```

### 编码质量与文件大小的权衡

对于 JPEG 编码，质量参数映射到不同的压缩级别：

```rust
impl Encoder for JpegEncoder {
    fn quality(&mut self, q: u8) -> &mut Self {
        self.quality = match q {
            0..=20 => q,               // 低质量，高压缩
            21..=60 => q,              // 中等
            61..=85 => q,              // 高质量
            86..=95 => q,              // 极高，文件巨大
            96..=100 => {
                // 95+ 时使用无损模式（如果编解码器支持）
                self.lossless = true;
                100
            }
        };
        self
    }
}
```

默认输出质量为 92（高质量，合理大小）。

## ImageInfo 结构

解码器在 `open()` 和 `read_metadata()` 中返回结构化的图像元数据：

```rust
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub color_space: ColorSpace,
    pub pixel_format: PixelFormat,

    // 格式特定信息
    pub has_alpha: bool,
    pub orientation: Orientation,
    pub frame_count: u32,           // 多帧格式（GIF、TIFF）
    pub has_embedded_thumbnail: bool,
    pub thumbnail_size: Option<(u32, u32)>,

    // 元数据
    pub exif: Option<ExifData>,
    pub xmp: Option<String>,
    pub icc_profile: Option<Vec<u8>>,
    pub format: ImageFormat,
    pub file_size: u64,
    pub compression_ratio: Option<f32>,
}
```

## 各格式实现细节

### JPEG

| 属性 | 值 |
|------|-----|
| 底层库 | `mozjpeg`（通过 `mozjpeg-sys` FFI） |
| 解码速度 | ~60MP/s |
| 编码速度 | ~40MP/s |
| 特殊支持 | 渐进式、无损旋转、Exif 保留 |

JPEG 解码使用 `libjpeg-turbo` 的 `mozjpeg` 分支，以获得更好的压缩比。编码时支持设置色度子采样（4:4:4、4:2:2、4:2:0）。

### PNG

| 属性 | 值 |
|------|-----|
| 底层库 | `png` crate（纯 Rust） |
| 解码速度 | ~20MP/s |
| 编码速度 | ~10MP/s |
| 特殊支持 | 8/16 bit、灰度/RGB/RGBA、隔行扫描 |

PNG 编码器利用 `miniz_oxide` 进行 DEFLATE 压缩，支持 1-9 的压缩级别。APNG（动画 PNG）通过帧列表支持。

### TIFF

| 属性 | 值 |
|------|-----|
| 底层库 | `tiff` crate + 自定义扩展 |
| 特殊支持 | 多页 TIFF、BigTIFF（>4GB）、多种压缩 |

TIFF 格式支持多种压缩方案：
- 无压缩
- LZW 压缩
- Deflate 压缩
- PackBits 压缩
- CCITT Group 4（二值图像）

### RAW

RAW 解码通过 `libraw`（基于 `dcraw` 的 C++ 库）的 Rust FFI 封装实现。

```rust
pub struct RawDecoder {
    raw: libraw_sys::LibRaw,
    params: RawDecodeParams,
    image_info: Option<ImageInfo>,
}

pub struct RawDecodeParams {
    pub demosaic_algorithm: DemosaicAlgorithm,
    pub enable_lens_correction: bool,
    pub enable_noise_reduction: bool,
    pub enable_shadow_correction: bool,
    pub enable_highlight_recovery: bool,
    pub output_color_space: ColorSpace,
    pub output_bit_depth: u8,
    pub user_white_balance: Option<(f64, f64, f64, f64)>,
    pub camera_white_balance: bool,
    pub auto_white_balance: bool,
}
```

去马赛克算法可选：
```rust
pub enum DemosaicAlgorithm {
    Linear,          // 线性插值（快速）
    VNG,             // Variable Number of Gradients
    PPG,             // Patterned Pixel Grouping
    AHD,             // Adaptive Homogeneity-Directed
    DCB,             // DCB interpolation
    AMaZE,           // Aliasing Minimization and Zipper Elimination
    Rcd,             // Refined Consistent Detection
    Lmmse,           // Linear Minimum Mean Square Error
}
```

默认使用 AMaZE 算法，它在质量和速度之间提供了良好的平衡。

## I/O 模式

### 零拷贝读取

对于大于 50MB 的文件，解码器自动启用内存映射（mmap）读取：

```rust
impl<T: AsRawFd> ReadSource for T {
    fn create_reader(path: &Path) -> Result<Box<dyn Read + Send>, IoError> {
        let metadata = std::fs::metadata(path)?;
        if metadata.len() > MMAP_THRESHOLD {
            // 启用 mmap
            MmapReader::new(path)
        } else {
            // 普通文件读取
            Ok(Box::new(std::fs::File::open(path)?))
        }
    }
}
```

`MmapReader` 将文件映射到虚拟内存，操作系统按需加载页面，避免了手动缓冲区的复制开销。

### 流式写入

编码器支持流式输出，无需提前知道完整的输出大小：

```rust
impl Encoder for JpegEncoder {
    fn encode(&mut self, buffer: &ImageBuffer, writer: &mut dyn Write) -> Result<(), IoError> {
        // 逐行编码并写入
        for row in 0..buffer.height() {
            let row_data = buffer.row_u8(row)?;
            self.compressor.write_row(row_data)?;
        }
        self.compressor.finish(writer)?;
        Ok(())
    }
}
```

## 格式探测（Format Probing）

PhotoPipeline 支持通过文件内容（而不是仅靠扩展名）进行格式探测：

```rust
pub fn probe_format(reader: &mut dyn Read) -> Result<Option<ImageFormat>, IoError> {
    // 读取前 16 字节用于格式识别
    let mut magic = [0u8; 16];
    reader.read_exact(&mut magic)?;

    match &magic[..] {
        [0xFF, 0xD8, 0xFF, ..] => Ok(Some(ImageFormat::Jpeg)),
        [0x89, b'P', b'N', b'G', ..] => Ok(Some(ImageFormat::Png)),
        [0x49, 0x49, 0x2A, 0x00, ..] | [0x4D, 0x4D, 0x00, 0x2A, ..] => Ok(Some(ImageFormat::Tiff)),
        [b'R', b'I', b'F', b'F', ..] => {
            // 进一步区分 WebP、CR2 等
            probe_riff_format(&magic)
        }
        [0x00, 0x00, 0x00, _, b'f', b't', b'y', b'p', ..] => Ok(Some(ImageFormat::Heic)),
        _ => probe_raw_format(&magic),
    }
}
```

## 与其他模块的交互

```mermaid
flowchart TD
    subgraph "imgcore-io"
        FM[FormatManager]
        DEC[Decoder]
        ENC[Encoder]
        INF[ImageInfo]
    end

    subgraph "依赖库"
        BUF[imgcore-buffer<br/>ImageBuffer]
        META[imgcore-meta<br/>EXIF/XMP]
        COLOR[imgcore-color<br/>ICC 配置]
    end

    subgraph "使用方"
        DAG[imgcore-dag<br/>输入/输出节点]
        THUMB[imgcore-thumb<br/>缩略图生成]
        PLUGIN[imgcore-plugin<br/>格式插件]
        STATE[imgcore-state<br/>文件库管理]
    end

    DEC -->|写入像素| BUF
    DEC -->|提取元数据| META
    DEC -->|嵌入 ICC| COLOR
    ENC -->|读取像素| BUF
    ENC -->|嵌入元数据| META

    DAG -->|打开/保存| FM
    THUMB -->|快速解码| DEC
    PLUGIN -->|注册自定义格式| FM
    STATE -->|读取文件信息| INF
```

## Lazy Decoding 策略

在文件浏览器中，不需要解码完整图像。`lazy decode` 策略仅读取元数据（尺寸、缩略图、EXIF），延迟完整解码到编辑器打开时：

```rust
pub fn open_lazy(path: &Path) -> Result<LazyImage, IoError> {
    let format = probe_from_path(path)?;
    let decoder = create_decoder(format, path)?;
    let info = decoder.read_metadata()?;
    Ok(LazyImage {
        path: path.to_owned(),
        format,
        info,
        decoder: Mutex::new(Some(decoder)),
    })
}
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| FormatManager + 注册 | ~300 |
| Decoder / Encoder trait 定义 | ~200 |
| JPEG 编解码 | ~500 |
| PNG 编解码 | ~400 |
| TIFF 编解码 | ~450 |
| RAW 解码（libraw FFI） | ~700 |
| WebP / AVIF / HEIC | ~400 |
| 格式探测 | ~200 |
| 元数据提取 | ~300 |
| I/O 工具（mmap、流） | ~250 |
| 测试 | ~500 |
| **合计** | **~4,200** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| JPEG 解码（10MP，全尺寸） | < 200 ms |
| JPEG 编码（10MP，q=92） | < 300 ms |
| PNG 解码（10MP） | < 400 ms |
| RAW 解码（24MP AMaZE） | < 2 s |
| RAW 解码缩略图（1920px） | < 300 ms |
| 元数据读取（无需解码像素） | < 50 ms |
| 格式探测 | < 5 ms |
| mmap 加速比（200MB+ 文件） | > 2x |
