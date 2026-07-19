# imgcore SP2 设计 spec: 格式 I/O + 色彩/元数据

- **日期**: 2026-07-19
- **范围**: 子项目 2 / 4 (`SP2`)
- **关联仓库**: PhotoPipeline
- **依赖**: SP1 已完成(ImageF32, ImageOp trait, DAG 引擎, MetaDataBag)

---

## 1. 全局架构

### 1.1 SP2 在全系统中的位置

```
SP1 (核心 + DAG + 插件) ── SP2 (格式 I/O + 色彩/元数据)
                             ↓
                         SP3 (Tauri 后端 + 批处理)
                             ↓
                         SP4 (Web 前端 + 节点编辑器)
```

SP2 在 SP1 之上添加文件读写和色彩处理能力。SP3 依赖 SP2 的文件批量处理能力。

### 1.2 SP2 覆盖

| 模块 | 内容 |
|------|------|
| 格式读取 | LibRaw(RAW: DNG/CR2/NEF/ARW/RAF/ORF) + libjxl(JXL) + ravif(AVIF) + libheif(HEIF) + image crate(JPEG/PNG/TIFF/WebP) |
| 格式写入 | libjxl(JXL 全参数) + ravif(AVIF 全参数) + libheif(HEIF 10bit 444) + image crate(TIFF/JPEG/PNG/WebP) |
| 元数据 | EXIF/IPTC/XMP/MakerNote 读取写入(读写独立) |
| 色彩管理 | ICC v4.4 任意 profile 互转(保持输入色彩空间为工作空间) |
| 3D LUT | .cube v1/v2 解析 + tri-linear/tetrahedral/pyramid 插值 |
| GPS | 坐标解析 + Gaode/Baidu/Google 地理编码(完整后端,SP4 做前端) |
| 时间移动 | EXIF DateTime + delta 偏移 |

### 1.3 不在 SP2 内

- GPS 地图前端(Leaflet/MapLibre) → SP4
- Tauri 后端胶水 → SP3
- DAG 节点编辑器 → SP4
- 批量处理调度 → SP3

---

## 2. 技术选型与依赖矩阵

### 2.1 C 库 + vcpkg

| 库 | 用途 | 许可证 | vcpkg 配方 | Rust binding |
|----|------|--------|-----------|-------------|
| LibRaw | RAW 解码(800+ 相机) | LGPL-2.1 | `libraw` | `libraw-rs` |
| libjxl | JPEG-XL 编解码 | BSD-3 | `libjxl` | `jpegxl-rs` |
| rav1e/ravif | AVIF 编码(纯 Rust) | BSD-2 | (纯 Rust) | `ravif` |
| dav1d | AV1 解码 | BSD-2 | `dav1d` | `dav1d-rs` |
| libheif | HEIF 容器 | LGPL-3 | `libheif` | `libheif-rs` |
| lcms2 | ICC profile 处理 | MIT | `lcms2`(已有) | `lcms2-rs` |
| libjpeg-turbo | JPEG(可选) | IJG | 纯 Rust fallback | `image` crate |
| libwebp | WebP(可选) | BSD-3 | 纯 Rust fallback | `image` crate |

**版本策略**: 通过 `cargo-vcpkg` 锁定版本。

### 2.2 纯 Rust crate

| Crate | 用途 |
|-------|------|
| `image` | JPEG/PNG/TIFF/WebP 编解码 |
| `kamadak-exif` | EXIF 标签解析/构建 |
| `chrono` | 时间戳处理 |
| `reqwest` | HTTP 地理编码 API |
| `schemars` | 编码参数 JSON Schema |

---

## 3. crate 模块分解

### 3.1 `imgcore-io` crate

```
crates/imgcore-io/
├── Cargo.toml
├── src/
│   ├── lib.rs             # re-exports + CodecRegistry
│   ├── reader.rs          # ImageReader trait
│   ├── writer.rs          # ImageWriter trait
│   ├── format.rs          # FormatDetector (magic bytes)
│   ├── registry.rs        # CodecRegistry
│   ├── errors.rs          # IoError
│   ├── readers/
│   │   ├── mod.rs
│   │   ├── raw.rs         # LibRawReader
│   │   ├── jxl.rs         # JpegXlReader
│   │   ├── avif.rs        # AvifReader (ravif)
│   │   ├── heif.rs        # HeifReader (libheif)
│   │   └── standard.rs    # ImageReader (image crate)
│   └── writers/
│       ├── mod.rs
│       ├── jxl.rs         # JpegXlWriter
│       ├── avif.rs        # AvifWriter (ravif)
│       ├── heif.rs        # HeifWriter (libheif 10bit 444)
│       └── standard.rs    # ImageWriter (image crate)
```

### 3.2 `imgcore-color` crate

```
crates/imgcore-color/
├── Cargo.toml
├── src/
│   ├── lib.rs             # re-exports
│   ├── transform.rs       # IccTransform (lcms2)
│   ├── lut.rs             # CubeLut (.cube 解析 + 插值)
│   ├── working_space.rs   # WorkingSpace
│   ├── gamut.rs           # 色域映射
│   └── errors.rs          # ColorError
```

### 3.3 `imgcore-gps` crate

```
crates/imgcore-gps/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── coord.rs           # GPS 坐标解析 (DMS ↔ decimal)
│   ├── geocode.rs         # GeocodeProvider trait + Gaode/Baidu/Google impl
│   ├── timezone.rs        # 时间戳 + UTC 偏移
│   ├── api.rs             # HTTP 请求抽象
│   └── errors.rs          # GpsError
```

---

## 4. 关键接口契约

### 4.1 `ImageReader` trait

| 项 | 说明 |
|---|------|
| **职责** | 从文件系统读取图像文件,返回 SharedImage + MetaDataBag |
| **输入** | path: &Path, params: Option<&Value>(解码参数) |
| **输出** | (SharedImage, MetaDataBag) |
| **不变量** | 返回的 SharedImage 始终是 32 位浮点 Interleaved RGBA;MetaDataBag 包含 EXIF/IPTC/XMP;颜色空间标记为输入文件空间 |
| **错误** | 文件不存在 → IoError::NotFound;格式不匹配 → IoError::FormatMismatch;解码内部失败 → IoError::Decode |

```rust
#[async_trait]
pub trait ImageReader: Send + Sync {
    fn format_name(&self) -> &'static str;
    fn can_read(&self, path: &Path) -> bool;
    async fn read(&self, path: &Path, params: &Value) -> Result<(SharedImage, MetaDataBag), IoError>;
}
```

### 4.2 `ImageWriter` trait

| 项 | 说明 |
|---|------|
| **职责** | 将 SharedImage + MetaDataBag 写入文件系统 |
| **输入** | path: &Path, image: &SharedImage, meta: &MetaDataBag, params: &Value |
| **输出** | 写入成功或错误 |
| **不变量** | write 后的文件可由对应的 reader 读回,像素值精度在 1e-4 内;元数据 roundtrip 完整 |
| **错误** | 目标目录不可写 → IoError::Permission;编码失败 → IoError::Encode;OOM → IoError::Memory |

```rust
#[async_trait]
pub trait ImageWriter: Send + Sync {
    fn format_name(&self) -> &'static str;
    fn supported_extensions(&self) -> &[&'static str];
    async fn write(&self, path: &Path, image: &SharedImage, meta: &MetaDataBag, params: &Value) -> Result<(), IoError>;
}
```

### 4.3 `CodecRegistry`

| 项 | 说明 |
|---|------|
| **职责** | 管理所有 reader/writer,按格式名自动路由 |
| **输入** | registrer(reader/writer) + detect(path) |
| **输出** | read(path) → (SharedImage, MetaDataBag); write(path, image, meta) → () |
| **不变量** | 每个格式最多 1 个 reader + 1 个 writer;format_name 全局唯一 |

```rust
pub struct CodecRegistry { readers: HashMap<String, Box<dyn ImageReader>>, writers: HashMap<String, Box<dyn ImageWriter>> }
impl CodecRegistry {
    pub fn new() -> Self;
    pub fn register_reader(&mut self, r: Box<dyn ImageReader>);
    pub fn register_writer(&mut self, w: Box<dyn ImageWriter>);
    pub fn detect(&self, path: &Path) -> Option<String>;
    pub async fn read(&self, path: &Path) -> Result<(SharedImage, MetaDataBag), IoError>;
    pub async fn write(&self, path: &Path, image: &SharedImage, meta: &MetaDataBag) -> Result<(), IoError>;
}
```

### 4.4 `FormatDetector`

| 项 | 说明 |
|---|------|
| **职责** | 基于文件签名(魔术字节)判断格式,不依赖文件扩展名 |
| **支持格式** | DNG CR2 NEF ARW RAF ORF PEF RW2 RWZ JPEG PNG TIFF WebP JXL AVIF HEIF BMP(JPEG作为后备) |
| **不变量** | 不 panic on 空文件 / 损坏文件 |

### 4.5 `IccTransform` (lcms2)

| 项 | 说明 |
|---|------|
| **职责** | 任意 ICC profile 互转(32 位浮点 RGBA) |
| **输入** | src_icc bytes / dst_icc bytes / src_image / intent |
| **输出** | 转换后的 ImageF32 |
| **不变量** | 转换精度与 lcms2 一致;Perceptual / Saturation / RelativeColorimetric / AbsoluteColorimetric 四色映射 |
| **错误** | 无效 ICC → ColorError::InvalidProfile; 转换失败 → ColorError::Transform |

### 4.6 `CubeLut` (3D LUT)

| 项 | 说明 |
|---|------|
| **职责** | 解析 Iridas .cube v1/v2,应用三维三线性插值 |
| **输入** | path / raw bytes |
| **输出** | Lut3D 数据结构 |
| **不变量** | 支持 2..256 阶;支持 1D LUT + 3D LUT 级联;identity LUT 产生 identity 输出 |
| **算法** | 默认 tri-linear;可选 tetrahedral(高质);可选 pyramid(压缩) |
| **错误** | 格式错误 → LUTError::Parse; 阶数超出范围 → LUTError::Dimension |

### 4.7 DAG Input/Output 节点

**FileInput** (实装 SP1 的 ImageInput):

```rust
pub struct FileInput {
    path: PathBuf,
    reader: String,
    params: Value,       // 解码参数
    registry: Arc<CodecRegistry>,
}
impl ImageOp for FileInput {
    fn process(&self, ctx: &mut OpContext, _inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        let (img, meta) = self.registry.read(&self.path).wait()?;
        Ok(vec![img])
    }
}
```

**FileOutput** (实装 SP1 的 FileOutput):

```rust
pub struct FileOutput {
    path: PathBuf,
    format: String,
    params: Value,       // 编码参数
    registry: Arc<CodecRegistry>,
}
impl ImageOp for FileOutput {
    fn process(&self, ctx: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs.first().ok_or(OpError::InvalidInput("no input"))?;
        self.registry.write(&self.path, img, &MetaDataBag::new()).wait()?;
        Ok(inputs.to_vec())  // 传递图像继续
    }
}
```

---

## 5. 数据流

### 5.1 文件解码流

```
[用户选择文件]
    ↓
FormatDetector::detect()  // 读前 16 字节签名
    ↓
匹配 reader(RAW / JXL / AVIF / HEIF / Standard)
    ↓
reader.read(path, params)
    ↓
┌───────────────── RAW 路径(LibRaw) ────────────────┐
│ unpack() → dcraw_process() → 16-bit → 32-bit float │
│ → post-process(色差/黑电平/光度) → ImageF32       │
│ + MetaDataBag (EXIF/IPTC/XMP/MakerNote)            │
└────────────────────────────────────────────────────┘
    ↓
SharedImage → DAG 处理
```

### 5.2 文件编码流

```
[DAG 处理后 SharedImage]
    ↓
ImageWriter::write(path, img, meta, params)
    ↓
格式路由(按扩展名/显式格式)
    ↓
┌─ JPEG-XL ───┐  ┌─ AVIF ──┐  ┌─ HEIF ─────┐  ┌─ Standard ─┐
│ libjxl       │  │ ravif   │  │ libheif     │  │ image crate│
│ effort=1-9   │  │ qmin/   │  │ encoder=x265 │  │ q=0-100    │
│ distance=0.1 │  │ qmax    │  │ crf=0-51    │  │ lossless   │
│ alpha        │  │ speed   │  │ 10bit 444   │  │ progressive│
│ ...          │  │ ...     │  │ ...         │  │ ...        │
└──────────────┘  └─────────┘  └─────────────┘  └────────────┘
    ↓
[文件写入完成]
```

### 5.3 色彩转换流

```
ImageF32 (camera native / sRGB / Adobe RGB)
    ↓
IccTransform::new(src_icc_bytes, dst_icc_bytes, intent)
    ↓
lcms2 内部: ∵ B2A0 → CLUT → 矩阵 → 色域映射
    ↓
ImageF32 (target space: Display P3 / ProPhoto / ACES / Rec.2020)
```

### 5.4 3D LUT 流

```
.cube 文件 → CubeLut::parse()
    ↓
LutNode (ImageOp trait)
    ↓
process():
    for each pixel (x, y):
        r,g,b = pixel.float
        r_out,g_out,b_out = lut.interpolate(r,g,b)  // tri-linear
        pixel = (r_out, g_out, b_out, alpha)
    ↓
ImageF32 (LUT applied)
```

### 5.5 元数据流(策略 B: 读写独立)

```
[文件] → reader.read() → MetaDataBag {exif, iptc, xmp, makernote}
    ↓
DAG 管线: metadata 节点编辑 MetaDataBag (不修改像素)
    ↓
writer.write()  →  从 MetaDataBag 提取各字段写入文件
```

---

## 6. 测试策略

### 6.1 Git LFS Fixtures

```
tests/fixtures/
├── sample.dng          (DNG/Darktable 通用)
├── sample.cr2          (CR2/佳能 EOS R5)
├── sample.nef          (NEF/尼康 Z7)
├── sample.arw          (ARW/索尼 A7R4)
├── sample.raf          (RAF/富士 GFX100)
├── sample.jpg          (JPEG 2048x2048)
├── sample.png          (PNG 2048x2048 RGBA 16-bit)
├── sample.tif          (TIFF LZW)
├── sample.exr          (OpenEXR HDR)
├── sample.jxl          (JPEG-XL)
├── sample.avif         (AVIF 10bit)
├── sample.heic         (HEIF 10bit 444)
├── test.cube           (3D LUT Iridas .cube 33x33x33)
└── profile.icc         (Display P3 ICC)
```

### 6.2 E2E 测试(60+)

**类别 1: 解码完整性** (15 case)
- 每种格式至少 1 E2E: 读取 → 检查 dimensions/channels/metadata

**类别 2: 编码 Roundtrip** (15 case)
- 每种格式: encode → decode → hash 一致性(±1e-4)

**类别 3: 元数据 Roundtrip** (10 case)
- EXIF / IPTC / XMP / MakerNote 写入回读

**类别 4: 色彩/3D LUT** (10 case)
- ICC 互转 / .cube 解析 / 插值精度

**类别 5: 对抗/边界** (10 case)
- 空文件 / 损坏文件 / 超大尺寸 / Unicode 路径 / 并发访问

### 6.3 对抗测试

| 类别 | 输入 | 预期 |
|------|------|------|
| 格式混淆 | .exe 重命名 .jpg | signature 检测拒绝 |
| 空结构 | 0 字节所有格式 | 优雅错误,不 panic |
| 超大LUT | 257³ .cube | 拒绝/回退到 256³ |
| 损坏 ICC | truncate bytes | lcms2 返回错误 |
| 超大 stride | 64KB 行填充 | 解码不越界 |
| 并发写入 | 10线程写同文件 | 文件锁 / EEXIST |
| OOM 注入 | 分配 10GB buffer | OOM 不 panic |
| Unicode 路径 | 中文/日文文件名 | 跨平台正确处理 |

### 6.4 Fuzzing (5 targets)

| Target | 输入 | 验证 |
|--------|------|------|
| `format_detector` | 任意字节 | 不 panic |
| `exif_parser` | 任意字节 | 不 OOM |
| `icc_parser` | 任意字节 | lcms2 正确错误 |
| `cube_lut_parser` | 任意文本 | 不 panic |
| `jpeg_decoder` | 任意字节 | 不 panic |

### 6.5 性能基准

| 基准 | 目标 |
|------|------|
| 解码 2000 万像素 RAW | ≤ 5s |
| 编码 1080p → JPEG-XL effort=3 | ≤ 3s |
| ICC 互转 1080p sRGB → Display P3 | ≤ 500ms |
| 3D LUT 33³ 三线性插值 1080p | ≤ 100ms |
| 元数据写入 1000 张 | ≤ 30s |

---

## 7. 验收标准

1. ✅ 每格式(E2E)解码/编码测试通过
2. ✅ Roundtrip 测试 ≥ 15 case
3. ✅ 元数据读写 ≥ 10 case
4. ✅ 色彩/LUT ≥ 10 case
5. ✅ 对抗测试 ≥ 10 case
6. ✅ Fuzzing ≥ 5 targets, 每 target 1M runs
7. ✅ Clippy -D warnings
8. ✅ cargo fmt --check
9. ✅ 性能基准满足(7 表)
10. ✅ GitHub Actions CI(Linux + Windows)全绿
11. ✅ Git LFS fixture 文件存在
12. ✅ FileInput / FileOutput 节点集成到 DAG 测试通过
13. ✅ libraw-rs / jpegxl-rs / ravif / libheif-rs vcpkg 在 Linux+Windows 编译通过

---

## 8. 工作量估算

| 模块 | 工作量(单人周) | LOC 估算 |
|------|--------------|---------|
| imgcore-io: readers (RAW + JXL + AVIF + HEIF + Standard) | 3 周 | ~2500 |
| imgcore-io: writers (JXL + AVIF + HEIF + Standard) | 2 周 | ~1800 |
| imgcore-io: FormatDetector + CodecRegistry | 1 周 | ~400 |
| imgcore-color: IccTransform (lcms2) | 1.5 周 | ~600 |
| imgcore-color: CubeLUT + 插值 | 1.5 周 | ~800 |
| imgcore-gps | 1 周 | ~500 |
| DAG FileInput/FileOutput 集成 | 0.5 周 | ~200 |
| 测试 + fuzz + CI | 2 周 | ~1000 |
| **合计** | **~12.5 周(单人)** | **~8000 LOC** |

---

## 9. 风险与缓解

| 风险 | 等级 | 缓解 |
|------|------|------|
| libheif Windows 编译困难 | 高 | fallback: HEIF 读/写走纯 Rust rav1e + manual ISOBMFF |
| LibRaw 2000 万像素解码 > 5s | 中 | 初始无降采样,optional half-size read |
| `image` crate 与 32 位浮点的转换效率 | 中 | image 读为 u8/u16 → 转换为 f32;批量用 rayon |
| Google/Gaode/Baidu API 密钥管理 | 低 | SP3 做密钥 UI 配置,SP2 只需抽象 trait |
| 3D LUT 大阶数(129³) 内存 | 中 | 129³ × f32 × 3 = 8MB,可接受 |

---

## 10. 附录: 编码参数矩阵

### JPEG-XL 全参数

| 参数 | 类型 | 范围 | 默认 | 说明 |
|------|------|------|------|------|
| `effort` | integer | 1-9 | 7 | 编码努力度 |
| `distance` | float | 0.1-15 | 1.0 | Butteraugli 距离 |
| `quality` | integer | 0-100 | 90 | 与 distance 绑定 |
| `alpha_quality` | integer | 0-100 | 90 | 透明度质量 |
| `decodingspeed` | integer | 0-4 | 0 | 解码速度偏好 |
| `use_container` | bool | — | false | ISO 容器格式 |

### AVIF 全参数

| 参数 | 类型 | 范围 | 默认 |
|------|------|------|------|
| `quality` | integer | 0-100 | 90 |
| `min_quantizer` | integer | 0-63 | 1 |
| `max_quantizer` | integer | 0-63 | 10 |
| `speed` | integer | 0-10 | 6 |
| `bit_depth` | integer | 8/10/12 | 10 |
| `chroma_subsampling` | string | 444/422/420 | 444 |
| `tile_cols_log2` | integer | 0-6 | 0 |
| `tile_rows_log2` | integer | 0-6 | 0 |

### HEIF 全参数

| 参数 | 类型 | 范围 | 默认 |
|------|------|------|------|
| `quality` | integer | 0-100 | 90 |
| `codec` | string | x265/rav1e | x265 |
| `crf` | integer | 0-51 | 18 |
| `preset` | string | ultrafast/medium/slow | medium |
| `bit_depth` | integer | 8/10/12 | 10 |
| `chroma_format` | string | 444/422/420 | 444 |
| `lossless` | bool | — | false |

---

## 文档元信息

- **状态**: 待审(2026-07-19)
- **下一步**: 用户审查本 spec → 调用 writing-plans 创建实现计划
- **关联**: SP1(核心)已完成;SP3(Tauri 后端)依赖 SP2
