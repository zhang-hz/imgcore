# imgcore SP2 设计 spec: 格式 I/O + 色彩/元数据

- **日期**: 2026-07-19
- **作者**: imgcore 项目架构设计(用户与 superpowers:brainstorming)
- **范围**: 子项目 2 / 4 (`SP2`)
- **关联仓库**: PhotoPipeline
- **依赖**: SP1(核心 + DAG + 插件)已完成

> **本文档为设计 spec**,不包含实现代码。所有接口均以"职责 / 输入 / 输出 / 不变量 / 错误"五元组描述,实现时由代码填充。

---

## 目录

1. [全局架构与依赖关系](#1-全局架构与依赖关系)
2. [SP2 范围与不在范围内](#2-sp2-范围与不在范围内)
3. [SP2 架构总览](#3-sp2-架构总览)
4. [SP2 模块布局与 C 依赖矩阵](#4-sp2-模块布局与-c-依赖矩阵)
5. [关键接口契约](#5-关键接口契约)
6. [数据流与时序](#6-数据流与时序)
7. [完备性深度审视](#7-完备性深度审视)
8. [测试策略](#8-测试策略)
9. [验收标准](#9-验收标准)
10. [工作量与时间线](#10-工作量与时间线)
11. [风险与缓解](#11-风险与缓解)
12. [附录:DIY vs Crate 调研对比](#12-附录diy-vs-crate-调研对比)
13. [附录:编码参数矩阵](#13-附录编码参数矩阵)
14. [附录:Cross-Platform 注意事项](#14-附录cross-platform-注意事项)
15. [附录:术语表](#15-附录术语表)

---

## 1. 全局架构与依赖关系

### 1.1 SP2 在全系统中的位置

```
SP1 (核心 + DAG + 插件) ── SP2 (格式 I/O + 色彩/元数据) ── SP3 (Tauri 后端 + 批处理)
                                                                └── SP4 (Web 前端 + 节点编辑器)
```

1. **SP1 提供**: ImageF32(32 位浮点)、ImageOp trait、DAG 引擎、MetaDataBag
2. **SP2 提供**: 文件读/写能力、色彩管理(ICC + 3D LUT)、GPS、时间移动
3. **SP3 消费**: SP2 的批量读写能力 + Tauri 桥接
4. **SP4 消费**: SP2 的 GPS/元数据/编码参数 JSON Schema

### 1.2 SP2 在 SP1 接口上的叠加

| SP1 接口 | SP2 如何使用 | 改动? |
|---------|-------------|------|
| `ImageF32` | 解码结果存入 ImageF32;编码从 ImageF32 读取 | 无(复用) |
| `SharedImage` | 解码器返回 SharedImage;编码器接收 SharedImage | 无(复用) |
| `MetaDataBag` | 解码填充 → DAG 编辑 → 编码写入 | 无(复用) |
| `ImageOp` trait | FileInput / FileOutput 节点实现 | 无(复用 trait) |
| `DAG engine` | FileInput → 处理链 → FileOutput 流水线 | 无 |
| `ColorSpaceTag` | ICC 转换后更新 tag | 无 |
| `IccProfile` | 实装(SP1 仅为 stub) | SP1 stub → SP2 完全实装 |
| `FormatDetector` | 新增模块 | 新增 |
| `CodecRegistry` | 新增模块 | 新增 |
| `ImageReader` trait | 新增 | 新增 |
| `ImageWriter` trait | 新增 | 新增 |

---

## 2. SP2 范围与不在范围内

### 2.1 SP2 包含

| 模块 | 内容 | 说明 |
|------|------|------|
| **格式读取层** | RAW(DNG/CR2/NEF/ARW/RAF/ORF/PEF)+JPEG+PNG+TIFF+WebP+JXL+AVIF+HEIF | 解码到 32 位浮点 RGBA |
| **格式写入层** | 同上+全参数(JPEG-XL effort/distance/alpha;AVIF qmin/qmax/speed;HEIF 10bit 444 等) | 32 位浮点 RGBA → 编码 |
| **FormatDetector** | 基于魔术字节的格式识别(不依赖扩展名) | 读前 16 字节 |
| **EXIF/IPTC/XMP** | 读取全部 tag + 写入核心字段 | 读写独立策略 |
| **MakerNote** | 厂商私有数据的解析与保留 | Canon/Nikon/Sony/Fuji |
| **ICC v4.4** | 任意 profile 互转(lcms2) | 保持输入色彩空间为工作空间 |
| **3D LUT** | Iridas .cube v1/v2 解析 + 三维插值 | tri-linear/tetrahedral/pyramid |
| **时间移动** | EXIF DateTime 读取 + delta 偏移写入 | chrono |
| **GPS 后端** | 坐标解析 + Gaode/Baidu/Google 地理编码 API 封装 | 仅后端,UI 交给 SP4 |
| **DAG Input/Output** | FileInput + FileOutput 节点(直接调 CodecRegistry) | DAG 集成 |

### 2.2 SP2 不包含

| 内容 | 移交 |
|------|------|
| GPS 地图前端(Leaflet/MapLibre/瓦片加载) | SP4 |
| Tauri 后端胶水/命令 | SP3 |
| 批量处理调度/分组 | SP3 |
| 缩略图生成 | SP3 |
| 节点编辑器 UI | SP4 |
| GPS 密钥配置 UI | SP3 |

---

## 3. SP2 架构总览

```
┌──────────────────────────────────────────────────────────────┐
│ SP2: 格式 I/O + 色彩/元数据                                  │
├──────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌───────────────────┐   │
│  │ Format I/O    │  │ Color Mgmt   │  │ Metadata/GPS      │   │
│  │              │  │              │  │                   │   │
│  │ CodecRegistry│  │ IccTransform │  │ MetaDataBag 读写   │   │
│  │ ImageReader  │  │ CubeLut      │  │ GPS 坐标/地理编码  │   │
│  │ ImageWriter  │  │ WorkingSpace │  │ 时间移动           │   │
│  │ FormatDetect │  │ (保持不变)    │  │ EXIF 编辑          │   │
│  └──────┬───────┘  └──────┬───────┘  └────────┬──────────┘   │
│         │                 │                   │             │
│         └────────┬────────┴─────────┬─────────┘             │
│                  ▼                  ▼                        │
│         ┌────────────────┐  ┌──────────────┐               │
│         │  DAG 集成      │  │ 测试/验证     │               │
│         │ FileInput      │  │ real fixtures │               │
│         │ FileOutput     │  │ golden hash   │               │
│         │ LUT Node       │  │ E2E 60+ case │               │
│         │ Metadata Node  │  │ fuzz 5 targets│               │
│         └────────────────┘  └──────────────┘               │
├──────────────────────────────────────────────────────────────┤
│ External (vcpkg): LibRaw / libjxl / libheif / dav1d / lcms2  │
│ Pure Rust: image crate / ravif / exif / chrono / reqwest     │
└──────────────────────────────────────────────────────────────┘
```

### 3.1 关键不变量

1. **解码 → 32 位浮点 RGBA**: 所有格式(包括 8-bit JPEG/PNG)解码后统一为 `ImageF32`(f32 RGBA interleaved)
2. **编码 → 全参数**: 每个编码格式暴露所有可调参数到 JSON Schema
3. **元数据读写独立**: Input 读取 → MetaDataBag → Output 写入,不通过像素管线
4. **保持输入色彩空间**: 不在解码层做色彩转换;ICC 转换在需要时由显式算子进行
5. **格式检测优先魔数**: FormatDetector 读文件签名,不信任扩展名
6. **错误隔离**: 单个文件解码失败不 panic;CodecRegistry 返回 IoError

---

## 4. SP2 模块布局与 C 依赖矩阵

### 4.1 crate 布局

```
PhotoPipeline/crates/
├── imgcore-io/           # 格式 I/O (新增 ~5300 LOC)
├── imgcore-color/        # 色彩 + 3D LUT (新增 ~1400 LOC)
├── imgcore-gps/          # GPS 后端 (新增 ~500 LOC)
└── (已有 SP1 crates)
```

#### imgcore-io (~5300 LOC)

```
crates/imgcore-io/
├── Cargo.toml
├── src/
│   ├── lib.rs                    # re-exports + CodecRegistry 聚合
│   ├── reader.rs                 # ImageReader trait
│   ├── writer.rs                 # ImageWriter trait
│   ├── format.rs                 # FormatDetector (魔数表)
│   ├── registry.rs               # CodecRegistry
│   ├── errors.rs                 # IoError (thiserror)
│   ├── readers/
│   │   ├── mod.rs
│   │   ├── raw.rs                # LibRawReader
│   │   ├── jxl.rs                # JpegXlReader (jpegxl-rs)
│   │   ├── avif.rs               # AvifReader (ravif + dav1d)
│   │   ├── heif.rs               # HeifReader (libheif-rs)
│   │   └── standard.rs           # StdImageReader (image crate)
│   ├── writers/
│   │   ├── mod.rs
│   │   ├── jxl.rs                # JpegXlWriter (全参数)
│   │   ├── avif.rs               # AvifWriter (ravif, 全参数)
│   │   ├── heif.rs               # HeifWriter (libheif, 10bit 444, 全参数)
│   │   └── standard.rs           # StdImageWriter (image crate)
│   ├── metadata/
│   │   ├── mod.rs
│   │   ├── exif.rs               # EXIF 读取/写入
│   │   ├── iptc.rs               # IPTC 读取/写入
│   │   ├── xmp.rs                # XMP 读取/写入
│   │   └── makernote.rs          # MakerNote 解析/保留
│   └── time.rs                   # 时间移动
├── tests/
│   ├── e2e_category1_decode.rs
│   ├── e2e_category2_encode.rs
│   ├── e2e_category3_metadata.rs
│   ├── e2e_category4_color.rs
│   └── e2e_category5_adversarial.rs
└── fixtures/ (git lfs)
    ├── sample.dng / .cr2 / .nef / .arw / .raf
    ├── sample.jpg / .png / .tif / .webp
    ├── sample.jxl / .avif / .heic
    └── test.cube / profile.icc
```

#### imgcore-color (~1400 LOC)

```
crates/imgcore-color/
├── Cargo.toml
├── src/
│   ├── lib.rs                    # re-exports
│   ├── transform.rs              # IccTransform (lcms2 包装)
│   ├── lut.rs                    # CubeLut 解析 (.cube v1/v2)
│   ├── interpolate.rs            # 三维插值 (tri-linear / tetrahedral / pyramid)
│   ├── gamut.rs                  # 色域映射 (intent handling)
│   └── errors.rs                 # ColorError (thiserror)
└── tests/
    ├── icc_roundtrip_test.rs
    ├── lut_parse_test.rs
    └── lut_interpolate_test.rs
```

#### imgcore-gps (~500 LOC)

```
crates/imgcore-gps/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── coord.rs                  # DMS ↔ decimal 坐标转换
│   ├── geocode.rs                # GeocodeProvider trait
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── gaode.rs              # 高德 API
│   │   ├── baidu.rs              # 百度 API
│   │   └── google.rs             # Google API
│   ├── timezone.rs               # 时区 + UTC 偏移
│   └── errors.rs                 # GpsError
└── tests/
    └── coord_test.rs
```

### 4.2 C 依赖矩阵 (vcpkg)

| 库 | 用途 | 许可证 | vcpkg port | Rust binding | 跨平台难度 |
|----|------|--------|-----------|-------------|-----------|
| **LibRaw** | RAW 解码 | LGPL-2.1 | `libraw` | `libraw-rs` | 中(仅 C) |
| **libjxl** | JPEG-XL 编解码 | BSD-3 | `libjxl` | `jpegxl-rs` | 高(C++17+SIMD) |
| **dav1d** | AV1 解码 | BSD-2 | `dav1d` | `dav1d-rs` | 中(C + NASM) |
| **libheif** | HEIF 容器 | LGPL-3 | `libheif` | `libheif-rs` | 中(C++) |
| **lcms2** | ICC 色彩 | MIT | `lcms2`(已有) | `lcms2-rs` | 低(纯 C) |

### 4.3 纯 Rust crate

| Crate | 用途 | 替代 C 库 | 版本 |
|-------|------|----------|------|
| `image` | JPEG/PNG/TIFF/WebP 编解码 | libjpeg/libpng/libtiff | 0.25 |
| `ravif` | AVIF 编码 | libavif | 0.11 |
| `dav1d-rs` | AV1 解码绑定 | — | 0.5 |
| `kamadak-exif` | EXIF 解析 | ExifTool | 0.6 |
| `chrono` | 时间偏移 | — | 0.4 |
| `reqwest` | 地理编码 HTTP | curl | 0.12 |
| `serde`/`serde_json` | JSON 序列化 | — | 1 |
| `schemars` | 编码参数 JSON Schema | — | 0.8 |
| `thiserror` | 错误类型 | — | 1 |

---

## 5. 关键接口契约

> 每个接口用"职责 / 输入 / 输出 / 不变量 / 错误"五元组描述。

### 5.1 ImageReader trait

| 项 | 说明 |
|---|------|
| **职责** | 从文件系统读取图像文件,解码为 32 位浮点 RGBA + 附带元数据 |
| **输入** | path(&Path) + params(&Value,解码参数) |
| **输出** | (SharedImage, MetaDataBag) — ImageF32 始终为 f32 RGBA interleaved |
| **不变量** | - 返回的 ImageF32 始终在 linear float 色彩空间(非 gamma 压缩)<br>- 元数据包含 EXIF + IPTC + XMP(若有)<br>- 原始 RAW 颜色矩阵保存在 MetaDataBag 的 MakerNote 子字段<br>- 缩放/旋转等基础 EXIF Orientation 已应用到输出图像<br>- 解码器不修改输入文件 |
| **错误** | 文件不存在 → `IoError::NotFound`;格式不匹配 → `IoError::FormatMismatch`;解码失败 → `IoError::Decode { format, reason }`;OOM → `IoError::Memory` |

```rust
#[async_trait]
pub trait ImageReader: Send + Sync {
    fn format_name(&self) -> &'static str;
    fn can_read(&self, path: &Path) -> bool;
    async fn read(&self, path: &Path, params: &Value) -> Result<(SharedImage, MetaDataBag), IoError>;
}
```

### 5.2 ImageWriter trait

| 项 | 说明 |
|---|------|
| **职责** | 将 32 位浮点图像 + 元数据编码为指定格式写入文件 |
| **输入** | path(&Path) + image(&SharedImage) + meta(&MetaDataBag) + params(&Value,编码参数) |
| **输出** | 成功或错误 |
| **不变量** | - 写入后的文件可由对应 ImageReader 读回,像素值 ±1e-4 一致<br>- 元数据 roundtrip: EXIF/IPTC/XMP 核心字段完整保留<br>- 颜色空间:写入时按照目标格式的 ICC profile 或 nclx 标记转换<br>- 不修改源 ImageF32 |
| **错误** | 目录不可写 → `IoError::Permission`;编码失败 → `IoError::Encode { format, reason }`;OOM → `IoError::Memory`;参数校验失败 → `IoError::InvalidParam` |

```rust
#[async_trait]
pub trait ImageWriter: Send + Sync {
    fn format_name(&self) -> &'static str;
    fn supported_extensions(&self) -> &[&'static str];
    async fn write(&self, path: &Path, image: &SharedImage, meta: &MetaDataBag, params: &Value) -> Result<(), IoError>;
}
```

### 5.3 CodecRegistry

| 项 | 说明 |
|---|------|
| **职责** | 注册/管理所有格式的 reader 和 writer;提供单点文件读写入口 |
| **输入** | register_reader / register_writer / detect(path) |
| **输出** | read(path) → (SharedImage, MetaDataBag);write(path, image, meta) → () |
| **不变量** | - 每种格式最多 1 个 reader + 1 个 writer<br>- format_name 全局唯一<br>- detect 不 panic,失败返回 None 而非错误<br>- read/write 自动路由到对应格式的 reader/writer |
| **错误** | detect 返回 None → `IoError::Unsupported`;读/写失败 → 对应 reader/writer 的错误 |

```rust
pub struct CodecRegistry {
    readers: HashMap<String, Box<dyn ImageReader>>,
    writers: HashMap<String, Box<dyn ImageWriter>>,
}
impl CodecRegistry {
    pub fn new() -> Self;
    pub fn register_reader(&mut self, r: Box<dyn ImageReader>);
    pub fn register_writer(&mut self, w: Box<dyn ImageWriter>);
    pub fn detect(&self, path: &Path) -> Option<String>;
    pub async fn read(&self, path: &Path) -> Result<(SharedImage, MetaDataBag), IoError>;
    pub async fn write(&self, path: &Path, image: &SharedImage, meta: &MetaDataBag) -> Result<(), IoError>;
}
```

### 5.4 FormatDetector

| 项 | 说明 |
|---|------|
| **职责** | 读取文件前 16 字节魔术签名,判断图像格式,不依赖扩展名 |
| **输入** | path(&Path) 或 data(&[u8]) |
| **输出** | 格式名(如 "dng" / "cr2" / "jxl" / "avif") |
| **不变量** | - 空/损坏文件 → None(不 panic)<br>- 格式优先顺序: DNG > CR2 > NEF > ARW > ... > JXL > AVIF > HEIF > JPEG > PNG > TIFF > WebP<br>- 魔数比较为前缀匹配(JPEG = [0xFF,0xD8,0xFF] 0-2字节) |
| **错误** | I/O 错误 → IoError::NotFound (非读取签名失败,而是文件本身不可读) |

**魔数表:**
| 格式 | 偏移 | 签名字节 |
|------|------|---------|
| DNG/TIFF | 0 | `0x49 0x49 0x2A 0x00` + `0x08 0x00 0x00 0x00`(DNG magic) |
| CR2 | 8 | `43 52 02 00`("CR\0\0") |
| NEF | 0 | `49 49 2A 00` + NEF 标识(MakerNote 判断) |
| JPEG | 0 | `FF D8 FF` |
| PNG | 0 | `89 50 4E 47 0D 0A 1A 0A` |
| JXL | 0 | `FF 0A` 或 `00 00 00 0C 4A 58 4C 20 0D 0A 87 0A` |
| AVIF | 4 | `66 74 79 70 61 76 69 66`("ftypavif") |
| HEIF | 4 | `66 74 79 70 6D 69 66 31`("ftypmif1") 或 `68 65 69 63`("heic") |
| WebP | 8 | `57 45 42 50`("WEBP") |

### 5.5 IccTransform (lcms2)

| 项 | 说明 |
|---|------|
| **职责** | 使用 lcms2 对 32 位浮点 RGBA 图像在任意 ICC profile 之间转换 |
| **输入** | src_icc(&[u8]) + dst_icc(&[u8]) + image(&SharedImage) + intent(Intent) |
| **输出** | ImageF32(已转换) |
| **不变量** | - 转换后 ImageF32 的 color_space tag 与 dst_icc 匹配<br>- Perceptual / Saturation / RelativeColorimetric / AbsoluteColorimetric 四 intent 全部支持<br>- 透明通道(alpha)不变<br>- 不修改源图像 |
| **错误** | src_icc 无效 → `ColorError::InvalidProfile("src")`;dst_icc 无效 → `ColorError::InvalidProfile("dst")`;lcms2 内部失败 → `ColorError::Transform(reason)`;大图 OOM → `ColorError::Memory` |

### 5.6 CubeLut (3D LUT)

| 项 | 说明 |
|---|------|
| **职责** | 解析 Iridas .cube v1/v2 文件,提供三维查色表插值 |
| **输入** | path(&Path) 或 data(&[u8]) |
| **输出** | Lut3D { title, domain_min/max, size: u8, data: Vec<[f32;3]> } |
| **不变量** | - 支持 `LUT_3D_SIZE N`(N=[2,256]),带 1D LUT 级联<br>- 输出坐标域为 [domain_min, domain_max],默认 [0,1]<br>- identity LUT(线性插值) → 输出 ≈ 输入(±EPSILON)<br>- 插值算法可选: tri-linear(默认), tetrahedral(高质), pyramid(压缩) |
| **错误** | 解析失败 → `LUTError::Parse(reason)`;维度 > 256 → `LUTError::DimensionExceeded`;空数据 → `LUTError::Empty` |

### 5.7 FileInput (DAG 节点)

| 项 | 说明 |
|---|------|
| **职责** | 作为 DAG 的源节点,读取文件并输出 SharedImage |
| **输入** | path(PathBuf) + reader(String,格式名或自动) + params(Value,解码参数) + registry(`Arc<CodecRegistry>`) |
| **输出** | `Vec<SharedImage>`(单一输出) |
| **不变量** | - 实现 ImageOp trait,可作为 DAG 的 Input 节点<br>- 调用 CodecRegistry.read() 内部实现<br>- 可缓存解码结果(相同 path + params 时复用) |
| **错误** | 文件不存在 → OpError::IoError;格式不匹配 → OpError::InvalidInput;解码失败 → OpError::IoError |

### 5.8 FileOutput (DAG 节点)

| 项 | 说明 |
|---|------|
| **职责** | 作为 DAG 的汇点节点,将上游图像写入文件 |
| **输入** | path(PathBuf) + format(String) + params(Value,编码参数) + registry(`Arc<CodecRegistry>`) |
| **输出** | `Vec<SharedImage>`(传递上游图像) |
| **不变量** | - 写入操作发生在 process() 内部<br>- 写入后仍向上游传递图像(支持 DAG 分叉) |
| **错误** | 目录不可写 → OpError::IoError;编码失败 → OpError::InternalError |

### 5.9 GeocodeProvider (GPS)

| 项 | 说明 |
|---|------|
| **职责** | 将 GPS 坐标与地址之间互相转换,支持 Gaode/Baidu/Google 三家 |
| **输入** | coord(lat/lon) → 地址;address(字符串) → 坐标 |
| **输出** | (lat, lon) 或 Address 结构体 |
| **不变量** | - 三家 API 同一抽象接口<br>- API key 通过配置传入(不在代码中硬编码)<br>- 请求失败返回 GpsError::Request,不 panic |
| **错误** | API 密钥无效 → `GpsError::Auth`;网络断开 → `GpsError::Network`;坐标越界 → `GpsError::InvalidCoord` |

### 5.10 CoordParser

| 项 | 说明 |
|---|------|
| **职责** | EXIF 中的 GPS 度分秒(DMS)格式与十进制度数(DEC)之间的互转 |
| **输入** | DMS: `[dd, mm, ss, ref]`(参考 Direction: N/S/E/W) |
| **输出** | DEC: ±dd.dddd |
| **不变量** | - DMS → DEC 是可逆的(±1e-12 精度)<br>- 参考方向: N/E 为正,S/W 为负 |
| **错误** | mm > 59 → `GpsError::InvalidDms`;ss >= 60 → `GpsError::InvalidDms` |

### 5.11 IoError (thiserror)

```rust
#[derive(Debug, thiserror::Error)]
pub enum IoError {
    #[error("file not found: {0}")] NotFound(String),
    #[error("format not recognized: {0}")] Unsupported(String),
    #[error("format mismatch: expected {expected}, got {actual}")] FormatMismatch { expected: String, actual: String },
    #[error("{format} decode error: {reason}")] Decode { format: &'static str, reason: String },
    #[error("{format} encode error: {reason}")] Encode { format: &'static str, reason: String },
    #[error("parameter invalid: {0}")] InvalidParam(String),
    #[error("I/O error: {0}")] Io(#[from] std::io::Error),
    #[error("memory allocation failed")] Memory,
}
```

### 5.12 ColorError (thiserror)

```rust
#[derive(Debug, thiserror::Error)]
pub enum ColorError {
    #[error("invalid ICC profile ({0}): {1}")] InvalidProfile(String, String),
    #[error("ICC transform failed: {0}")] Transform(String),
    #[error("LUT parse error: {0}")] LutParse(String),
    #[error("LUT dimension {0} exceeded (max 256)")] LutDimensionExceeded(usize),
    #[error("memory allocation failed")] Memory,
}
```

### 5.13 GpsError (thiserror)

| 变体 | 说明 |
|------|------|
| `InvalidCoord` | 纬度不在 [-90,90] 或经度不在 [-180,180] |
| `InvalidDms` | DMS 值不合理(mm>59 或 ss>=60) |
| `Auth` | API 密钥无效 |
| `Network` | HTTP 请求失败 |
| `RateLimit` | API 调用超频 |
| `MissingField(String)` | EXIF 中 GPS 字段不存在 |

### 5.14 时间移动

| 项 | 说明 |
|---|------|
| **职责** | 对 MetaDataBag 中的 EXIF DateTime* 字段应用固定偏移 |
| **输入** | delta: Duration(可正可负) + meta: &mut MetaDataBag |
| **输出** | 更新后的日期字段 |
| **不变量** | - 同时修改 DateTimeOriginal / DateTimeDigitized / DateTime<br>- 偏移不影响其他字段(GPS/光圈/快门等) |
| **错误** | 原始日期字段不存在 → 跳过;格式不符合 EXIF → 跳过 |

---

## 6. 数据流与时序

### 6.1 文件解码流

```
[用户选择文件]
   ↓
FormatDetector::detect(path)
   ↓ 读前 16 字节签名
   ↓
匹配 reader (RAW / JXL / AVIF / HEIF / Standard)
   ↓
reader.read(path, params)
   ↓
┌─ RAW 路径(LibRaw) ──────────────────────────────────────────────┐
│ libraw.open_file() → unpack() → dcraw_process()                │
│ → 16-bit RGB → 正归一化到 [0,1] f32 → 插值拜尔 → 白平衡       │
│ → 镜头暗角校正 → 黑电平减 → 线性 → ImageF32                   │
│ → libraw.get_exif() → MetaDataBag {exif, makernote}            │
└────────────────────────────────────────────────────────────────┘
   ↓
┌─ JPEG 路径(image crate) ──────────────────────────────────────┐
│ image::open() → DynamicImage::to_rgba8() → f32 转换 → ImageF32  │
└────────────────────────────────────────────────────────────────┘
   ↓
(SharedImage, MetaDataBag)
   ↓ 返回给调用者 (DAG FileInput)
```

### 6.2 文件编码流

```
[用户配置编码参数 JSON]
   ↓
ImageWriter::write(path, image, meta, params)
   ↓
格式路由 (扩展名 / 显式格式名)
   ↓
┌─ JPEG-XL ──────────────────┐  ┌─ AVIF ─────────────┐  ┌─ HEIF ────────────┐
│ libjxl::Encoder::*          │  │ ravif::*            │  │ libheif::*         │
│ SetFrameInfo →             │  │ ColorCell {          │  │ create_encoder →   │
│ AddImageFrame →            │  │  rgba_pixels,        │  │ encode_image →     │
│ SetColorEncoding(icc) →    │  │  width,height,       │  │ set_metadata →     │
│ EncodeFile → .jxl          │  │  quality,format }    │  │ write → .heic      │
└────────────────────────────┘  └─────────────────────┘  └────────────────────┘
   ↓
[文件写入完成]
```

### 6.3 RAW 解码细节 (LibRaw)

```
LibRaw::open_buffer(path)
   ↓
LibRaw::unpack()            // 解码 RAW bayer 数据
   ↓
LibRaw::dcraw_process()     // 去马赛克 + 白平衡 + 镜头校正
   ↓
LibRaw::dcraw_make_mem_image(&img)  // 16-bit RGB → u16 数组
   ↓
// 后处理管线(在管线内,不在 LibRaw):
[16-bit → f32 normalization]
[Black level subtraction]
[White balance multiplication]
[Lens vignetting correction] (SP2 可选)
[Demosaic interpolation] (LibRaw 已做)
[Output linear ImageF32 RGBA]
   ↓
MetaDataBag {
    exif: 从 libraw.get_exif()
    makernote: 从 libraw.get_makernote_bytes()
    iptc: (RAW 通常无 IPTC)
    xmp: (RAW 通常无 XMP)
}
```

### 6.4 JPEG-XL 编码参数流

```
[用户调参 UI → JSON]
{
  "effort": 7,
  "distance": 0.5,
  "quality": 95,
  "alpha_quality": 95
}
   ↓
FileOutput.set_params(json)
   ↓
DAG evaluate → FileOutput.process()
   ↓
JpegXlWriter::write(path, img, meta, params)
   ↓
解析 params JSON → libjxl Encoder 参数
   ↓
编码 → .jxl
```

### 6.5 3D LUT 应用时序

```
[.cube 文件加载(DAG 预处理)]
   ↓
CubeLut::parse(path)
   ↓ 验证标题/维度/数据
   ↓
LutNode (实现 ImageOp)
   ↓
[每次 DAG evaluate 时]
   ↓ 上游图像 → inputs[0]
   ↓
for each pixel (x, y):
    (r,g,b) = pixel.rgb
    (ro,go,bo) = lut.interpolate(r,g,b)  # tri-linear
    pixel = (ro, go, bo, a)
   ↓
输出图像
```

### 6.6 ICC 色彩转换时序

```
[上游图像 → ImageF32 (camera native / sRGB)]
   ↓
ColorSpace::process()
   ↓
read params: { target: "display_p3", intent: "perceptual" }
   ↓
查找目标 ICC profile (内置 Preset / 外部文件)
   ↓
IccTransform::transform(&img, src_icc, dst_icc, intent)
   ↓
lcms2: B2A0 tag → CLUT → 矩阵 → 色域映射
   ↓
ImageF32 (target space) + ColorSpaceTag 更新
```

### 6.7 元数据 Roundtrip

```
[文件]
    ↓ ImageReader::read → MetaDataBag
    ↓
┌──────────────── 修改 ──────────────────┐
│ metadata 节点: (在 DAG 管线中编辑)      │
│ .exif_fields["Artist"] = "Zhang"        │
│ .iptc_fields["Keywords"] = "landscape"  │
│ .rating = 4                             │
│ .edit_history.push(EditRecord{...})     │
└─────────────────────────────────────────┘
    ↓
ImageWriter::write(path, image, &meta)
    ↓
writer internal: meta.exif → EXIF IFD
                  meta.iptc → IPTC tag
                  meta.xmp  → XMP tag
                  meta.icc  → ICC profile tag
    ↓
[文件包含全部元数据]
```

### 6.8 GPS 地理编码流

```
[EXIF GPS 坐标读取]
   ↓
CoordParser::dms_to_decimal(dd, mm, ss, ref) → ±dd.dddd
   ↓
GeocodeProvider::reverse_geocode(lat, lon) → Address
   ↓
[高德 API]   [百度 API]   [Google API]
   ↓           ↓             ↓
Address { country, province, city, street }
   ↓ 存入 MetaDataBag
```

### 6.9 错误传播

```
CodecRegistry::read(path)
   ↓
FormatDetector::detect(path)
   ↓ 失败 → IoError::NotFound
   ↓
reader.read(path, params)
   ↓ 解码失败 → IoError::Decode { format, reason }
   ↓
[DAG 中 FileInput 节点包装为 OpError::IoError]
   ↓
[DAG Scheduler = 节点标记 failed,不短路]
```

### 6.10 批量/连续文件处理(SP3 预留)

```
[batch_read(files)]
   ↓ ray_arch 并行
   ↓
reader.read(*) × N
   ↓
Vec<(SharedImage, MetaDataBag)>
   ↓
batch_write(results, format, params)
   ↓ ray_arch 并行
   ↓
Vec<Result<(), IoError>>
```

---

## 7. 完备性深度审视

### 7.1 SP2 补足清单 (C1-C20)

| ID | 项目 | 来源 | 优先级 |
|----|------|------|--------|
| C1 | FormatDetector 魔数表(≥ 12 种格式) | §5.4 | P0 |
| C2 | RAW 解码的镜头校正(Lensfun 数据) | §5.1 不变量 | P1 |
| C3 | 解码时 EXIF Orientation 自动应用 | §5.1 不变量 | P0 |
| C4 | 编码时嵌入 ICC profile | §5.2 不变量 | P0 |
| C5 | JPEG-XL 编码的 ICC 嵌入完整 | §13 参数 | P0 |
| C6 | HEIF 10bit 444 nclx 色彩元数据标记 | §13 参数 | P0 |
| C7 | 3D LUT 的 1D+3D 级联支持 | §5.6 不变量 | P1 |
| C8 | LUT 插值 tri-linear/tetrahedral/pyramid | §5.6 | P1 |
| C9 | GPS 多底图的 API key 配置通道 | §5.9 | P1 |
| C10 | 时间移动对 offset 的方向清晰说明(正值=未来) | §5.14 | P0 |
| C11 | 大图(>100MB)解码时内存预算监控 | §11 风险 | P1 |
| C12 | 编码参数 JSON Schema 自动生成 | §4.3 | P1 |
| C13 | Reader/Writer 的 async 支持(异步 I/O) | §5.1/5.2 | P0 |
| C14 | 元数据写入时字段冲突处理规则(EXIF 优先) | §5 策略 | P1 |
| C15 | LibRaw 解码缓存(同文件不重复解码) | §5.7 | P2 |
| C16 | 编码质量自动选择(基于目标格式) | §13 | P2 |
| C17 | 16-bit PNG 解码精度验证 | §8.2 | P0 |
| C18 | AvifWriter 透明通道编码 | §13 | P1 |
| C19 | 写入时文件锁检测(避免并发写入) | §8.5 对抗 | P1 |
| C20 | .cube LUT 文件编码(导出 .cube) | §5.6 | P2 |

### 7.2 已确认的 SP1 边界对齐

| SP1 接口 | SP2 的使用方式 | 确认状态 |
|---------|-------------|---------|
| ImageF32(Interleaved RGBA f32, 64B 行对齐) | 解码目标 / 编码源 | ✅ |
| SharedImage(`Arc<ImageF32>`) | CodecRegistry 的返回/参类型 | ✅ |
| MetaDataBag {exif, iptc, xmp, rating} | 解码填充 + 编码写入 | ✅ |
| ImageOp trait(process, set_params, schema) | FileInput/Output/LUTNode 实现 | ✅ |
| ColorSpaceTag enum | 解码后 tag + ICC transform 后更新 | ✅ |
| DAG engine(Graph, Scheduler) | FileInput → ... → FileOutput 作为 DAG 流程 | ✅ |

---

## 8. 测试策略

### 8.1 测试金字塔

```
            ╔══════════════════╗
            ║     E2E 60+     ║   系统级(解码/编码/元数据/色彩)
            ╠══════════════════╣
            ║ Adversarial 10+ ║   损坏文件/边界/OOM/并发
            ╠══════════════════╣
            ║ Roundtrip 15+   ║   encode → decode → hash 一致
            ╠══════════════════╣
            ║   Unit 30+      ║   每个 reader/writer smoke
            ╠══════════════════╣
            ║ Criterion Bench  ║   解码/编码/LUT 性能基准
            ╠══════════════════╣
            ║ Fuzzing 5 目标   ║   format/ICC/LUT/EXIF/JPEG
            ╚══════════════════╝
```

### 8.2 单元测试

- 每个 `pub` 函数/方法/test 实现至少 1 个单元测试
- line coverage ≥ 80%(关键模块 ≥ 90%)
- `cargo llvm-cov` 门禁

### 8.3 Git LFS Fixtures

| 类型 | 文件 | 大小(估) | 用途 |
|------|------|---------|------|
| DNG | sample.dng | ~25MB | Darktable 通用 RAW |
| CR2 | sample.cr2 | ~30MB | 佳能 EOS R5 |
| NEF | sample.nef | ~35MB | 尼康 Z7 |
| ARW | sample.arw | ~40MB | 索尼 A7R4 |
| RAF | sample.raf | ~50MB | 富士 GFX100 |
| JPEG | sample.jpg | ~1MB | 标准 JPEG 2048 |
| PNG | sample.png | ~3MB | 16-bit RGBA |
| TIFF | sample.tif | ~5MB | LZW 压缩 TIFF |
| JXL | sample.jxl | ~2MB | JPEG-XL 编码 |
| AVIF | sample.avif | ~1.5MB | 10-bit AVIF |
| HEIC | sample.heic | ~2MB | 10bit 444 HEIF |
| .cube | test.cube | ~1MB | 33³ 3D LUT |
| ICC | profile.icc | ~5KB | Display P3 ICC |

### 8.4 E2E 测试分类(≥ 60 case)

#### 类别 1: 解码完整性(15)

1. DNG 解码 → dimensions/channels 正确
2. CR2 解码 → EXIF 含相机型号/镜头/ISO
3. NEF 解码 → 白平衡元数据正确
4. ARW 解码 → 色彩矩阵 tag 存在
5. RAF 解码 → Bayer pattern 正确
6. JPEG 解码 → 8-bit → f32 精度无截断
7. PNG 解码 → 16-bit → f32 精度在 1e-5 内
8. TIFF 解码 → LZW 解压后像素正确
9. WebP 解码 → 有损/无损模式均 OK
10. JPEG-XL 解码 → 解码器版本确认
11. AVIF 解码 → 10-bit → f32 精度
12. HEIF 解码 → nclx 色彩元数据存在
13. 多页 TIFF 读取第一页
14. Progressive JPEG 解码
15. WebP 带透明通道 → alpha 保留

#### 类别 2: 编码 Roundtrip(15)

1. JPEG-L: encode → decode → hash ±1e-4
2. AVIF: encode → decode → hash
3. HEIF 10bit 444: encode → decode → hash
4. TIFF uncompressed: encode → decode → pixel-exact
5. TIFF LZW: encode → decode → pixel-exact
6. PNG: encode → decode → pixel-exact (lossless)
7. JPEG q=95: encode → decode → PSNR ≥ 40dB
8. WebP lossless: encode → decode → pixel-exact
9. JXL effort=9 vs effort=1: 同输入→同输出
10. AVIF qmin=1 qmax=10: 高质量 → PSNR ≥ 45dB
11. HEIF lossless: encode → decode → pixel-exact
12. RGBA → PNG/WebP/JXL: alpha 保留
13. RGB 格式: encode → decode → channels=3
14. 编码无效参数: 超界 quality 被 clamp,不 panic
15. 编码到不存在的目录 → IoError::NotFound

#### 类别 3: 元数据 Roundtrip(10)

1. EXIF DateTimeOriginal 读写一致
2. EXIF GPS 坐标读写正确
3. IPTC 关键词批量写入
4. XMP 评级写入回读
5. MakerNote Canon 型号保留
6. EXIF 光圈/快门/ISO 批量写入
7. 版权字段: 空→写入→读取一致
8. EXIF Orientation 读取
9. 无元数据的图像→写入→读取(不添加多余 tag)
10. 时间偏移 +3h → DateTimeOriginal+3h

#### 类别 4: 色彩/3D LUT(10)

1. sRGB ↔ Display P3 ICC 互转
2. .cube 1D LUT 解析 + apply
3. .cube 3D LUT tri-linear 插值
4. tetrahedral 插值与 tri-linear 数值一致(±1e-5)
5. ICC profile description 读取
6. sRGB → Linear RGB (1,1,1) = (1,1,1)
7. sRGB → ProPhoto RGB 不 clips
8. LUT identity: 输入 == 输出
9. 49³ LUT 解析性能 ≤ 100ms
10. 无效 .cube → LUTError::Parse

#### 类别 5: 对抗/边界(10)

1. 0 字节文件 → IoError::Unsupported
2. 损坏 JPEG → 解码返回错误,不 panic
3. 损坏 RAW → LibRaw 返回错误,不 panic
4. 超大文件(2GB) → OOM 检查,优雅失败
5. 超大 .cube(257³) → LUTError::DimensionExceeded
6. EXIF 注入(billion laughs) → 安全
7. Unicode 路径(中文/日文文件名) → 跨平台正确
8. 编码同文件 1000 次 → 无内存泄漏
9. 并发读同一文件 → 正常
10. 文件名含空格/特殊字符 → 正确

### 8.5 对抗测试细节

| 对抗 | 输入 | 预期 |
|------|------|------|
| 格式混淆 | .exe 重命名 .jpg | FormatDetector 用魔数拒绝 |
| 空结构 | 0 字节 DNG/CR2/JXL | 优雅错误,不 panic |
| 超大 LUT | 257³ .cube | LUTError::DimensionExceeded |
| 损坏 ICC | truncate lcms2 header | ColorError::InvalidProfile |
| 超大 stride | 64KB 行填充 | 解码不越界,但报 OOM |
| 并发写入 | 10 线程同文件 | 文件锁/EACCES,不 panic |
| OOM 注入 | 分配 10GB buffer | IoError::Memory |
| Unicode 路径 | 中文/日文/emoji | 正确读写 |
| 递归 GPS | (0,0) → 地理编码 | 返回空地址 |
| 无效 UUID | ICC 无 profileID | 正常使用 tag |

### 8.6 Fuzzing (5 targets, 每 target ≥ 1M runs)

| Target | 输入 | 验证 |
|--------|------|------|
| `format_detector` | 任意字节(1-1024B) | 不 panic |
| `exif_parser` | 任意字节 | 不 OOM |
| `icc_parser` | 任意字节 | lcms2 正确处理 |
| `cube_lut_parser` | 任意 UTF-8 文本 | 不 panic |
| `jpeg_decoder` | 任意字节(1-64KB) | 不 panic |

### 8.7 性能基准

| 基准 | 目标 | 测量工具 |
|------|------|---------|
| 2000 万像素 RAW 解码 ≤ 5s | 单帧 | criterion |
| 1080p → JPEG-XL effort=3 ≤ 3s | 单帧 | criterion |
| ICC 互转 1080p sRGB → DP3 ≤ 500ms | 单帧 | criterion |
| 3D LUT 33³ 1080p ≤ 100ms | 单帧 | criterion |
| 元数据读取 1000 个文件 ≤ 30s | 批量 | criterion |
| FFI overhead (LibRaw / lcms2) ≤ 50μs/call | 每次 | criterion |

---

## 9. 验收标准

SP2 完成必须全部满足(18 项):

1. ✅ **解码**: 每种格式(E2E)解码测试通过(≥ 15 case)
2. ✅ **编码 Roundtrip**: ≥ 15 case, encode → decode → hash 一致(±1e-4)
3. ✅ **元数据**: ≥ 10 case, EXIF/IPTC/XMP 读写 roundtrip
4. ✅ **色彩/LUT**: ≥ 10 case, ICC 互转 + .cube 插值
5. ✅ **对抗测试**: ≥ 10 case,损坏文件/边界/OOM
6. ✅ **Fuzzing**: ≥ 5 targets, 每 target ≥ 1M runs 无 crash
7. ✅ **Cargo clippy -- -D warnings**: 全绿
8. ✅ **Cargo fmt --check**: OK
9. ✅ **Git LFS fixture**: 13+ 文件存在并可读取
10. ✅ **FileInput/FileOutput DAG 集成**: 端到端测试通过
11. ✅ **CI - Linux + Windows**: vcpkg + all tests 全绿
12. ✅ **CodeCov**: line coverage ≥ 80%
13. ✅ **Criterion 基准**: 运行并通过 baseline
14. ✅ **3D LUT identity → identity 输出**: (±epsilon)
15. ✅ **RGB 通道保留**: decode → encode 不引入通道偏移
16. ✅ **元数据不"蒸发"**: 编码中元数据完整写入
17. ✅ **64 字节行对齐**: 解码后的 ImageF32 stride 校验
18. ✅ **Zero panic**: 生产代码中无 unwrap/panic

---

## 10. 工作量与时间线

### 10.1 工作量估算

| 模块 | LOC | 时间(周) | 说明 |
|------|-----|---------|------|
| imgcore-io/reader.rs + 5 个 readers | ~2000 | 3 | RAW/JXL/AVIF/HEIF/Standard |
| imgcore-io/writer.rs + 4 个 writers | ~1500 | 2 | JXL/AVIF/HEIF/Standard |
| imgcore-io/format.rs + registry.rs | ~400 | 1 | FormatDetector + CodecRegistry |
| imgcore-io/metadata/* (4 文件) | ~600 | 1.5 | EXIF/IPTC/XMP/MakerNote |
| imgcore-io/time.rs | ~100 | 0.5 | 时间移动 |
| imgcore-color/transform.rs | ~400 | 1.5 | lcms2 包装 |
| imgcore-color/lut.rs + interpolate.rs | ~700 | 1.5 | .cube 解析 + 3 种插值 |
| imgcore-color/gamut.rs | ~200 | 0.5 | 色域映射 |
| imgcore-gps/* (4 文件) | ~500 | 1 | 坐标 + 地理编码 + 时区 |
| DAG 集成 (FileInput/FileOutput) | ~200 | 0.5 | DAG 节点 |
| 测试 + fuzz + CI | ~1500 | 2 | E2E/adversarial/bench/fuzz |
| **合计** | **~8100 LOC** | **~15 周(单人)** | 或 ~8 周(2 人) |

### 10.2 建议阶段

| 阶段 | 内容 | 时间 | 交付物 |
|------|------|------|--------|
| M2.1 | imgcore-io 骨架 + FormatDetector + CodecRegistry | 3 周 | 读取/写入路 |
| M2.2 | RAW 解码器(LibRaw) + 标准格式(image crate) | 3 周 | 解码 E2E 通过 |
| M2.3 | JPEG-XL + AVIF + HEIF 编码器 | 3 周 | 编码 Roundtrip 通过 |
| M2.4 | 元数据 + 时间移动 | 1.5 周 | 元数据 E2E |
| M2.5 | ICC 色彩 + 3D LUT | 2 周 | 色彩 E2E |
| M2.6 | GPS + DAG 集成 | 1 周 | GPS 后端 + FileInput/Output |
| M2.7 | 测试 + fuzz + CI + 验收 | 2 周 | 全部 ✅ |

---

## 11. 风险与缓解

| 风险 | 等级 | 缓解 |
|------|------|------|
| **libheif Windows 编译困难**(C++ + CMake + 大量选项) | 🔴 高 | fallback: HEIF 读取用纯 Rust rav1e + ISOBMFF 手写;写入仅支持 AVIF |
| **libjxl 编译时间极长**(C++17 + SIMD + 数千文件) | 🔴 高 | 仅静态链接需要的部分;vcpkg 二进制缓存 |
| **LibRaw 大图解码 > 5s** | 🟡 中 | 初始无降采样;后续增加 half-size 快速预览选项 |
| **image crate f32 转换效率** | 🟡 中 | image 读为 u8/u16 → 手动 convert + rayon;批量时分摊 |
| **GPS API key 管理** | 🟡 中 | 通过 SP3 Tauri 配置管理,SP2 只提供 trait |
| **3D LUT 129³ 内存峰值(8MB)** | 🟢 低 | 可接受;更大的 256³=50MB 需提示用户 |
| **Windows 文件路径长度限制(MAX_PATH)** | 🟡 中 | 代码用 std::path + `\\?\` 前缀处理路径 |
| **HEIF 10bit 444 编码器质量** | 🟡 中 | libheif 依赖系统编解码器;备选:直接写 AVIF(ravif) |

---

## 12. 附录:DIY vs Crate 调研对比

### 12.1 用 crate(SP2 友好)

| 功能 | 使用 crate | 理由 |
|------|-----------|------|
| RAW 解码 | `libraw-rs` | 事实标准,800+ 相机,活跃维护 |
| JPEG-XL 编解码 | `jpegxl-rs` | 完整 API 覆盖,参数全面 |
| AVIF 编码 | `ravif` | 纯 Rust,无需 C++ libavif |
| AV1 解码 | `dav1d-rs` | 最快 AV1 解码器 |
| HEIF 容器 | `libheif-rs` | 标准 HEIF 容器支持 |
| JPEG/PNG/TIFF/WebP | `image` crate | 纯 Rust,跨平台无痛 |
| ICC 处理 | `lcms2-rs` | 工业标准,32 位浮点支持 |
| EXIF 解析 | `kamadak-exif` | 纯 Rust,全面 tag 支持 |
| 时间处理 | `chrono` | 时间偏移/时区 |
| HTTP 请求 | `reqwest` | 异步高质 |
| JSON Schema | `schemars` | 自动生成编码参数 schema |

### 12.2 真正 DIY(无现成可用)

| 项目 | 原因 |
|------|------|
| **FormatDetector**(魔数表) | 每种格式的 magic bytes 不同,但模式统一;手写比用 crate 更可控 |
| **CodecRegistry** | manage reader/writer 的生命周期;无现成库 |
| **CubeLut 解析器** | 简单文本解析器 + 三维插值;无纯 Rust crate |
| **三维插值**(tri-linear/tetrahedral/pyramid) | 色彩查表的数学;无 Rust 专用库 |
| **DMS ↔ Decimal 坐标转换** | 简单数学转换 |
| **GeocodeProvider trait** | 多底图统一接口抽象 |
| **时间移动** | 简单 chrono 包装 |

### 12.3 DIY 工作量评估

| DIY 项 | LOC 估 | 复杂度 |
|--------|--------|--------|
| FormatDetector(12 种魔数) | ~150 | 低 |
| CodecRegistry | ~200 | 中 |
| CubeLut parser (.cube v1/v2) | ~300 | 中 |
| Tri-linear 插值 | ~100 | 中 |
| Tetrahedral 插值 | ~150 | 高 |
| Pyramid 插值 | ~200 | 高 |
| DMS ↔ Decimal 坐标 | ~80 | 低 |
| GeocodeProvider trait | ~100 | 中 |
| 时间移动 | ~50 | 低 |

---

## 13. 附录:编码参数矩阵

### 13.1 JPEG-XL

| 参数 | 类型 | 范围 | 默认 | Key |
|------|------|------|------|-----|
| effort | integer | 1-9 | 7 | 编码质量/速度折中 |
| distance | float | 0.1-15 | 1.0 | Butteraugli 视觉距离 |
| quality | integer | 0-100 | 90 | 与 distance 映射表 |
| alpha_quality | integer | 0-100 | 90 | 透明度通道质量 |
| decodingspeed | integer | 0-4 | 0 | 解码速度偏 |
| progressive_mode | bool | — | false | 渐进式解码 |
| intensity_target | float | 0-1000 | 255 | SDR 峰值(Cd/m²) |
| use_container | bool | — | false | ISO 容器格式(.jxl) |

### 13.2 AVIF (ravif)

| 参数 | 类型 | 范围 | 默认 | Key |
|------|------|------|------|-----|
| quality | integer | 0-100 | 90 | 整体质量 |
| min_quantizer | integer | 0-63 | 1 | 最小量化 |
| max_quantizer | integer | 0-63 | 10 | 最大量化 |
| speed | integer | 0-10 | 6 | 编码速度 |
| bit_depth | integer | 8 / 10 / 12 | 10 | 位深度 |
| chroma_subsampling | string | 444 / 422 / 420 | 444 | 色度采样 |
| tile_cols_log2 | integer | 0-6 | 0 | 瓦片列数 |
| tile_rows_log2 | integer | 0-6 | 0 | 瓦片行数 |
| alpha_quality | integer | 0-100 | 90 | 透明度质量 |
| premultiplied_alpha | bool | — | false | 预乘 alpha |

### 13.3 HEIF (libheif)

| 参数 | 类型 | 范围 | 默认 | Key |
|------|------|------|------|-----|
| quality | integer | 0-100 | 90 | 整体质量 |
| codec | string | x265 / rav1e | x265 | 编码器选择 |
| crf | integer | 0-51 | 18 | 编码常数速率 |
| preset | string | ultrafast/medium/slow | medium | 编码预设 |
| bit_depth | integer | 8 / 10 / 12 | 10 | 位深度 |
| chroma_format | string | 444 / 422 / 420 | 444 | 色度格式 |
| lossless | bool | — | false | 无损模式 |
| has_alpha | bool | — | false | alpha 通道存在 |

### 13.4 JPEG (image crate)

| 参数 | 类型 | 范围 | 默认 |
|------|------|------|------|
| quality | integer | 1-100 | 92 |
| progressive | bool | — | false |

### 13.5 TIFF

| 参数 | 类型 | 范围 | 默认 |
|------|------|------|------|
| compression | string | none / lzw / deflate | lzw |
| bit_depth | integer | 8 / 16 | 8 |

---

## 14. 附录:Cross-Platform 注意事项

| 问题 | Linux | Windows |
|------|-------|---------|
| LibRaw 编译 | `sudo apt install libraw-dev` | vcpkg,需 MSVC |
| libjxl 编译 | CMake 需 >= 3.19 | CMake + MSVC,需要 ninja |
| libheif 编译 | meson + ninja | vcpkg meson 支持 |
| dav1d 编译 | meson + nasm | nasm for Windows (vs2022) |
| lcms2 编译 | autoconf | vcpkg 配方成熟 |
| 文件路径 | UTF-8 everywhere | Windows UTF-8 codepage + `\\?\` |
| Unicode 测试 | Linux 原生 | Windows 需注意路径编码 |
| CI 缓存 | `actions/cache` + vcpkg | 同 Linux |

### vcpkg 配置

```json
// vcpkg.json
{
  "name": "imgcore",
  "version-string": "0.1.0",
  "dependencies": [
    "lcms2",
    "libraw",
    "libjxl",
    "libheif",
    "dav1d"
  ]
}
```

### Feature flags (Cargo.toml)

```toml
[features]
default = ["raw", "jxl", "avif", "heif", "standard"]
raw = ["libraw-rs"]
jxl = ["jpegxl-rs"]
avif = ["ravif", "dav1d-rs"]
heif = ["libheif-rs"]
standard = ["image"]
```

---

## 15. 附录:术语表

| 术语 | 含义 |
|------|------|
| **CodecRegistry** | 格式解码/编码器的注册表与路由中心 |
| **FormatDetector** | 基于文件签名(魔数)的图像格式识别器 |
| **ImageReader** | 图像文件的解码抽象 trait |
| **ImageWriter** | 图像文件的编码抽象 trait |
| **IccTransform** | 基于 lcms2 的 ICC profile 间色彩转换 |
| **CubeLut** | Iridas .cube 格式的 3D LUT 解析与插值 |
| **DMS** | 度分秒(Degree-Minute-Second)GPS 坐标表示 |
| **DEC** | 十进度(Decimal)GPS 坐标表示 |
| **Roundtrip** | 编码后立即解码验证一致性的测试方法 |
| **魔数(Magic bytes)** | 文件头部的前 x 字节,用于识别格式而不依赖扩展名 |
| **Tri-linear** | 3D 空间的 8 顶点线性插值,最简单 LUT 插值 |
| **Tetrahedral** | 3D 空间的 4 顶点插值,质量高于 tri-linear |
| **Pyramid** | 层级精度压缩的 LUT 插值,用于大 LUT |
| **nclx** | HEIF/AVIF 的色彩描述标记(NCLX colour property) |
| **CLUT** | Color Look-Up Table,ICC 内部的 3D 颜色表 |
| **B2A0** | ICC 中的 A2B/B2A 色彩转换 tag |
| **Perceptual intent** | ICC 感知色域映射,保视觉关系 |
| **RelativeColorimetric** | ICC 相对色度映射,保色度准确 |
| **nclx** | HEIF/AVIF 的色彩元数据标记 |
| **ISOBMFF** | ISO Base Media File Format,HEIF/AVIF 的基础容器 |
| **Butteraugli** | Google 的视觉差异度量,JPEG-XL 的质量目标 |
| **LCMS2** | Little CMS 2,工业级色彩管理引擎 |

---

## 文档元信息

- **状态**: 待审
- **下一步**: 用户审查本 spec → 调用 writing-plans 创建实现计划
- **关联**: SP1 spec(已实施);SP3/Tauri 后端依赖 SP2
