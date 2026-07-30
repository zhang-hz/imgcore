# imgcore-meta / imgcore-gps：元数据与地理信息

## 概述

`imgcore-meta` 和 `imgcore-gps` 是 PhotoPipeline 的元数据管理模块，负责解析、编辑和序列化图像文件中的 EXIF、XMP 和 GPS 元数据。这两个模块为整个管线提供结构化的元数据访问——从文件浏览器中显示拍照参数，到导出时保留版权信息，再到地图视图中定位拍摄地点。

现代数码相机在每张照片中嵌入了大量的元数据：相机型号、镜头信息、曝光参数、色彩配置、缩略图以及 GPS 坐标。RAW 格式更包含传感器级的元数据。正确解析和管理这些元数据，对于专业工作流至关重要。

## 模块职责划分

| 模块 | 职责 |
|------|------|
| `imgcore-meta` | EXIF、XMP 的解析、编辑、序列化，元数据生命周期管理 |
| `imgcore-gps` | GPS 坐标的解析、坐标转换、地理编码缓存、地图展示支持 |

两者在架构上分离的原因是：GPS 功能在照片地图视图、地理标签编辑等场景中独立使用，且依赖第三方地理编码服务，将其独立为子模块可以减少核心元数据模块的依赖。

## imgcore-meta：核心元数据引擎

### ExifData 结构

EXIF（Exchangeable Image File Format）数据被解析为类型安全的结构：

```rust
pub struct ExifData {
    /// IFD0：图像基本信息
    pub ifd0: Ifd0Data,

    /// Exif IFD：拍摄参数
    pub exif_ifd: ExifIfdData,

    /// GPS IFD：地理信息
    pub gps_ifd: GpsIfdData,

    /// Interoperability IFD
    pub interop_ifd: InteropIfdData,

    /// 缩略图 IFD（如果有内嵌缩略图）
    pub thumbnail: Option<ThumbnailIfd>,

    /// 所有 MakerNote 原始标签（厂商特定元数据）
    pub maker_notes: Vec<MakerNote>,

    /// 未识别的原始 IFD 条目（用于保留未知数据）
    pub raw_entries: Vec<RawEntry>,
}
```

各个子结构的定义示例：

```rust
pub struct Ifd0Data {
    pub make: Option<String>,           // 厂商，如 "Canon"
    pub model: Option<String>,          // 型号，如 "EOS R5"
    pub orientation: Option<Orientation>, // 相机朝向
    pub x_resolution: Option<Rational>,
    pub y_resolution: Option<Rational>,
    pub resolution_unit: Option<u16>,
    pub software: Option<String>,       // 处理软件
    pub datetime: Option<String>,       // 修改日期
    pub artist: Option<String>,         // 作者
    pub copyright: Option<String>,      // 版权
    pub image_description: Option<String>, // 图像描述
}

pub struct ExifIfdData {
    pub exposure_time: Option<Rational>,     // 曝光时间 (秒)
    pub f_number: Option<Rational>,          // 光圈值
    pub iso_speed: Option<u32>,              // ISO 感光度
    pub focal_length: Option<Rational>,      // 焦距 (mm)
    pub focal_length_35mm: Option<u16>,      // 等效 35mm 焦距
    pub date_time_original: Option<String>,  // 拍摄日期
    pub date_time_digitized: Option<String>, // 数字化日期
    pub shutter_speed: Option<Rational>,     // 快门速度 (APEX)
    pub aperture: Option<Rational>,          // 光圈 (APEX)
    pub exposure_bias: Option<Rational>,     // 曝光补偿 (EV)
    pub metering_mode: Option<MeteringMode>,
    pub exposure_program: Option<ExposureProgram>,
    pub white_balance: Option<WhiteBalanceMode>,
    pub flash: Option<FlashInfo>,
    pub color_space: Option<u16>,
    pub pixel_x_dimension: Option<u32>,
    pub pixel_y_dimension: Option<u32>,
    pub lens_model: Option<String>,
    pub lens_spec: Option<LensSpec>,
    pub subject_distance: Option<Rational>,
    pub digital_zoom_ratio: Option<Rational>,
    pub scene_capture_type: Option<u16>,
    pub body_serial_number: Option<String>,
}
```

### Rational 类型

EXIF 使用有理数（分子/分母对）表示多项数值：

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Rational {
    pub numerator: i32,
    pub denominator: i32,
}

impl Rational {
    pub fn as_f64(&self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }
    pub fn as_f32(&self) -> f32 {
        self.numerator as f32 / self.denominator as f32
    }
}
```

### EXIF 解析引擎

EXIF 解析是典型的"读取-解析-校验"流程：

```mermaid
flowchart TD
    A[原始字节] --> B[解析 TIFF 头<br/>字节序标识 + 偏移量]
    B --> C{有效的 TIFF 头?}
    C -->|否| Z[返回解析错误]
    C -->|是| D[读取 IFD0 条目]
    D --> E[按 Tag ID 分发解析器]
    E --> F{已知 Tag?}
    F -->|是| G[类型化解析器<br/>如 parse_orientation]
    F -->|否| H[保存为 RawEntry]
    G --> I[写入 ExifData 对应字段]
    H --> I
    I --> J{还有条目?}
    J -->|是| E
    J -->|否| K[解析子 IFD<br/>ExifIFD, GPS, Interop]
    K --> L{有 MakerNote?}
    L -->|是| M[试图解析 MakerNote<br/>厂商特定解析器]
    L -->|否| N[完成]
    M --> N
```

#### 字节序处理

EXIF 数据使用 TIFF 结构，支持小端序（Intel）和大端序（Motorola）：

```rust
pub enum ByteOrder {
    LittleEndian,  // 0x4949 (II)
    BigEndian,     // 0x4D4D (MM)
}
```

解析器在读取 TIFF 头时检测字节序，并在所有后续的数值读取中使用正确的字节序转换。`Reader` 工具结构封装了字节序敏感的读取：

```rust
pub struct ExifReader<'a> {
    data: &'a [u8],
    byte_order: ByteOrder,
}

impl ExifReader<'_> {
    fn read_u16(&self, offset: usize) -> Result<u16, MetaError> { ... }
    fn read_u32(&self, offset: usize) -> Result<u32, MetaError> { ... }
    fn read_rational(&self, offset: usize) -> Result<Rational, MetaError> { ... }
    fn read_string(&self, offset: usize, len: usize) -> Result<String, MetaError> { ... }
}
```

#### MakerNote 处理

相机厂商在 MakerNote 中存储了大量传感器级和设置级元数据。每个主要厂商有不同的编码格式：

```rust
pub enum MakerNote {
    Canon(CanonMakerNote),
    Nikon(NikonMakerNote),
    Sony(SonyMakerNote),
    Fujifilm(FujifilmMakerNote),
    Olympus(OlympusMakerNote),
    Panasonic(PanasonicMakerNote),
    Raw(Vec<u8>), // 未解析的原始 MakerNote
}
```

厂商特定解析器注册在 `MakerNoteRegistry` 中：

```rust
pub struct MakerNoteRegistry {
    parsers: HashMap<&'static str, Box<dyn MakerNoteParser>>,
}

impl MakerNoteRegistry {
    pub fn parse(&self, make: &str, data: &[u8]) -> MakerNote {
        self.parsers
            .get(make)
            .map(|p| p.parse(data))
            .unwrap_or(MakerNote::Raw(data.to_vec()))
    }
}
```

### XMP 解析

XMP（Extensible Metadata Platform）是 Adobe 推出的基于 XML 的元数据标准。PhotoPipeline 使用 `quick-xml` crate 进行解析：

```rust
pub struct XmpData {
    /// Dublin Core 元数据
    pub dc: DublinCore,

    /// IPTC 元数据
    pub iptc: IptcData,

    /// 相机原始元数据
    pub camera: CameraRawData,

    /// 处理历史记录
    pub history: Vec<ProcessingStep>,

    /// 评分和标签
    pub rating: Option<u8>,
    pub labels: Vec<String>,

    /// 区域元数据（裁剪、旋转等编辑状态）
    pub region_info: Option<RegionInfo>,

    /// 扩展的命名空间数据
    pub extensions: HashMap<String, serde_json::Value>,
}
```

XMP 使用"数据包"（packet）包装在文件中的 `<?xpacket begin=...?>` 和 `<?xpacket end=...?>` 之间。`XmpParser` 负责提取并解析这些数据包：

```rust
pub struct XmpParser;

impl XmpParser {
    /// 从字节中提取并解析 XMP 数据包
    pub fn parse(data: &[u8]) -> Result<XmpData, MetaError>;

    /// 在 JPEG 或 TIFF 数据中搜索 XMP 段的偏移
    pub fn find_xmp_offset(data: &[u8]) -> Option<usize>;

    /// 序列化 XMP 数据为 XML 字符串
    pub fn serialize(xmp: &XmpData) -> Result<String, MetaError>;
}
```

### 元数据编辑

元数据编辑遵循"读取-修改-写入"的工作流，但确保只修改目标字段而不影响其他元数据：

```rust
pub enum MetadataEdit {
    /// 覆盖单个字段
    SetField {
        group: MetadataGroup,
        tag: String,
        value: MetadataValue,
    },
    /// 删除单个字段
    RemoveField {
        group: MetadataGroup,
        tag: String,
    },
    /// 添加关键词
    AddKeyword(String),
    /// 移除关键词
    RemoveKeyword(String),
    /// 更新评分
    SetRating(u8),
    /// 设置版权信息
    SetCopyright {
        author: Option<String>,
        copyright: Option<String>,
        usage_terms: Option<String>,
    },
    /// GPS 坐标更新
    SetGps(GpsCoordinates),
    /// 移除 GPS 信息
    RemoveGps,
}
```

### 序列化

修改后的元数据需要写回到文件：

```rust
pub trait MetadataSerializer {
    fn serialize_exif(&self, data: &ExifData) -> Result<Vec<u8>, MetaError>;
    fn serialize_xmp(&self, data: &XmpData) -> Result<String, MetaError>;
    fn embed_into_jpeg(&self, jpeg_data: &[u8], meta: &ImageMetadata) -> Result<Vec<u8>, MetaError>;
    fn embed_into_tiff(&self, ...) -> Result<Vec<u8>, MetaError>;
    fn embed_into_png(&self, ...) -> Result<Vec<u8>, MetaError>;
}
```

Sidecar 文件支持：当不能或不希望修改原始文件时，元数据可以写为关联的 `.xmp` sidecar 文件。

## imgcore-gps：地理信息处理

### 坐标表示

```rust
pub struct GpsCoordinates {
    /// 纬度（-90 到 90），北正南负
    pub latitude: f64,
    /// 经度（-180 到 180），东正西负
    pub longitude: f64,
    /// 海拔（米）
    pub altitude: Option<f64>,

    /// GPS 时间戳（UTC）
    pub timestamp: Option<NaiveDateTime>,

    /// GPS 精度（米），来自 GPS 接收器
    pub h_accuracy: Option<f32>,
    pub v_accuracy: Option<f32>,

    /// 地标名称（来自反向地理编码缓存）
    pub landmark: Option<String>,
}

impl GpsCoordinates {
    /// 从 EXIF 的 GPS IFD 解析
    pub fn from_exif(gps_ifd: &GpsIfdData) -> Result<Self, GpsError>;

    /// 格式化为度分秒字符串，如 "39°54'12.6"N 116°23'30.1"E"
    pub fn to_dms_string(&self) -> String;

    /// 计算两点间的大圆距离（Haversine 公式）
    pub fn distance_to(&self, other: &GpsCoordinates) -> f64;

    /// 计算方位角（北偏东角度）
    pub fn bearing_to(&self, other: &GpsCoordinates) -> f64;
}
```

### EXIF GPS 解析

EXIF 中的 GPS 坐标以度/分/秒有理数的形式存储：

```rust
pub struct GpsIfdData {
    /// GPS 版本
    pub version: Option<[u8; 4]>,

    /// 纬度引用：'N' 或 'S'
    pub latitude_ref: Option<u8>,

    /// 纬度：[度, 分, 秒]，每个为 Rational
    pub latitude: Option<[Rational; 3]>,

    /// 经度引用：'E' 或 'W'
    pub longitude_ref: Option<u8>,

    /// 经度：[度, 分, 秒]
    pub longitude: Option<[Rational; 3]>,

    /// 海拔引用：0=海平面以上，1=海平面以下
    pub altitude_ref: Option<u8>,

    /// 海拔（米）
    pub altitude: Option<Rational>,

    /// 时间戳（UTC时，时分秒）
    pub timestamp: Option<[Rational; 3]>,

    /// 卫星信标
    pub satellites: Option<String>,

    /// GPS 精度（HDOP）
    pub h_dop: Option<Rational>,

    /// 图像方向（相对于真正北的方向）
    pub img_direction: Option<Rational>,

    /// 差异修正
    pub differential: Option<u16>,
}
```

坐标转换函数：

```rust
/// 将 EXIF 的 DMS 格式转换为十进制度数
pub fn dms_to_decimal(degrees: &Rational, minutes: &Rational, seconds: &Rational, ref_value: u8, north_or_east: u8) -> f64 {
    let mut decimal = degrees.as_f64().abs()
        + minutes.as_f64() / 60.0
        + seconds.as_f64() / 3600.0;

    if ref_value != north_or_east {
        decimal = -decimal;
    }

    decimal
}
```

### 反向地理编码

`GeoCoder` 接口允许将坐标转换为地名：

```rust
pub trait GeoCoder: Send + Sync {
    /// 反向地理编码：坐标 → 地名
    fn reverse_geocode(&self, coords: &GpsCoordinates) -> Result<PlaceInfo, GpsError>;

    /// 地理编码：地名 → 坐标
    fn geocode(&self, place: &str) -> Result<Vec<GpsCoordinates>, GpsError>;
}

pub struct PlaceInfo {
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub state: Option<String>,         // 州/省
    pub city: Option<String>,
    pub district: Option<String>,
    pub street: Option<String>,
    pub postal_code: Option<String>,
    pub formatted_address: String,
    pub landmark: Option<String>,
}
```

#### 内置 GeoCoder 实现

```rust
pub struct BuiltinGeoCoder {
    /// 本地地名数据库（基于 GeoNames 精简版）
    local_db: Option<GeoDatabase>,
    /// 在线服务提供者
    online_provider: Option<Box<dyn GeoCoder>>,
    /// 缓存
    cache: LruCache<String, PlaceInfo>,
}
```

`BuiltinGeoCoder` 采用两级查找：先查询本地数据库（预装的约 10 万条地名记录），如果未命中再查询在线服务（如 OpenStreetMap Nominatim）。结果缓存在 LRU 缓存中，避免重复请求。

### 地图坐标投影

为地图展示提供坐标转换工具：

```rust
pub struct MapProjection;

impl MapProjection {
    /// GPS 坐标 → Web Mercator (EPSG:3857) 瓦片坐标
    pub fn to_tile_coords(lat: f64, lon: f64, zoom: u8) -> (u32, u32);

    /// GPS 坐标 → Web Mercator 像素坐标
    pub fn to_pixel_coords(lat: f64, lon: f64, zoom: u8) -> (f64, f64);

    /// 计算两个坐标之间的地图距离（像素）
    pub fn pixel_distance(a: &GpsCoordinates, b: &GpsCoordinates, zoom: u8) -> f64;
}
```

## ImageMetadata 统一结构

`ImageMetadata` 是 EXIF、XMP 和 GPS 数据的统一容器：

```rust
pub struct ImageMetadata {
    pub exif: Option<ExifData>,
    pub xmp: Option<XmpData>,
    pub gps: Option<GpsCoordinates>,

    /// 解析时产生的警告
    pub warnings: Vec<String>,
}
```

该结构在 `imgcore-io` 模块中作为 `ImageInfo` 的一部分被返回，确保全链路一致性的元数据访问。

## 元数据安全策略

### 隐私保护

导出时，用户可以选择剥离隐私敏感的元数据：

```rust
pub enum PrivacyFilter {
    /// 保留所有元数据
    KeepAll,
    /// 移除 GPS 信息
    StripGps,
    /// 移除所有个人信息（作者、版权、GPS、日期等）
    StripPersonal,
    /// 移除所有元数据
    StripAll,
    /// 自定义规则
    Custom(Vec<MetadataEdit>),
}
```

### 校验与修复

解析时自动检测常见的元数据损坏：

- 无效的 IFD 偏移量（指向文件外的区域）
- 类型长度不匹配（如声明为字符串但 Tag 是数值）
- 非法的枚举值（如 ORIENTATION 为 0-8 之外的值）
- 日期格式异常

检测到异常时，解析器会记录警告但继续尝试解析，以最大化元数据可恢复性。

## 与其他模块的交互

```mermaid
flowchart TD
    subgraph "imgcore-meta"
        EXIF[ExifData + 解析器]
        XMP[XmpData + 解析器]
        EDIT[MetadataEdit 引擎]
        SER[MetadataSerializer]
    end

    subgraph "imgcore-gps"
        GPS[GpsCoordinates]
        GC[GeoCoder]
        MP[MapProjection]
    end

    subgraph "使用方"
        IO[imgcore-io<br/>解码 → 提取元数据<br/>编码 → 嵌入元数据]
        UI[用户界面<br/>元数据面板<br/>地图视图]
        STATE[imgcore-state<br/>文件库元数据检索]
        TASKS[imgcore-tasks<br/>异步地理编码]
    end

    IO -->|"提取"| EXIF
    IO -->|"提取"| XMP
    IO -->|"提取"| GPS
    EXIF -->|"GPS IFD 段"| GPS
    GPS -->|"反向地理编码"| GC
    UI -->|"修改"| EDIT
    EDIT -->|"应用"| SER
    SER -->|"写回"| IO
    STATE -->|"按日期/位置/相机查询"| EXIF
    STATE -->|"按位置查询"| GPS
    TASKS -->|"后台编码"| GC
    UI -->|"地图展示"| MP
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| EXIF 数据结构定义 | ~500 |
| EXIF 解析引擎 | ~700 |
| MakerNote 解析 | ~500 |
| XMP 解析/序列化 | ~400 |
| 元数据编辑引擎 | ~300 |
| 元数据序列化 | ~400 |
| GPS 坐标运算 | ~300 |
| 地理编码（内置 + 缓存） | ~350 |
| 地图投影工具 | ~200 |
| 隐私过滤 | ~150 |
| 测试 | ~500 |
| **合计** | **~4,300** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| JPEG 中 EXIF 完全解析 | < 5 ms |
| XMP 完全解析 | < 10 ms |
| MakerNote 解析（Canon CR3） | < 15 ms |
| 元数据编辑 + 重写（24MP JPEG） | < 20 ms |
| 反向地理编码（缓存命中） | < 1 ms |
| 反向地理编码（在线请求） | < 500 ms |
| GPS EXIF → GpsCoordinates | < 0.5 ms |
