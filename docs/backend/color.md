# imgcore-color：色彩空间与转换管线

## 概述

`imgcore-color` 是 PhotoPipeline 的色彩管理引擎，负责定义色彩空间、实现色彩转换管线、执行色域映射以及提供色彩外观匹配（CAM）功能。该模块确保图像在整个处理管线中保持色彩准确性和视觉一致性——从 RAW 解码到屏幕显示、从导出到打印输出的每一个环节。

色彩管理是专业图像处理软件的基石。一个常见的误区是认为 JPEG 已经是"成品"，但事实上 JPEG 的像素值依赖于嵌入的色彩配置文件进行正确解读。`imgcore-color` 模块的设计原则是：**所有像素数据在进入管线时都打上明确的色彩空间标签，在任何操作之前统一转换到工作色域（working color space），在输出时再转换到目标色域。**

## 色彩空间定义

### 色彩空间数学描述

`ColorSpaceDefinition` 结构体完整描述了一个色彩空间的色彩学特性：

```rust
pub struct ColorSpaceDefinition {
    /// 色彩空间标识
    pub id: SpaceId,
    /// 显示名称
    pub name: &'static str,
    /// 三原色 CIEXYZ 色度坐标 (x, y)
    pub primaries: [Chromaticity; 3],  // R, G, B
    /// 白点色度坐标 (x, y)
    pub white_point: Chromaticity,
    /// 色调映射曲线函数
    pub transfer_function: TransferFunction,
    /// 转换矩阵 (RGB→XYZ 线性空间)
    pub rgb_to_xyz: Mat3x3,
    /// 逆矩阵 (XYZ→RGB)
    pub xyz_to_rgb: Mat3x3,
}
```

`Chromaticity` 是 `(x: f64, y: f64)` 的二维色度坐标。`Mat3x3` 是 3x3 矩阵（内部使用 `[f64; 9]` 存储）。

### 内置色彩空间

系统内置了以下色彩空间的定义：

| 色彩空间 | 白点 | 用途 |
|----------|------|------|
| sRGB | D65 | 网页、消费显示器的标准色域 |
| Linear sRGB | D65 | 中间处理的工作色域（默认） |
| Adobe RGB (1998) | D65 | 专业打印、印刷输出 |
| ProPhoto RGB | D50 | 最大色域工作空间（支持宽色域 RAW） |
| Display P3 | D65 | Apple 和现代显示器的广色域 |
| Rec. 2020 | D65 | 4K/HDR 视频标准 |
| Rec. 709 | D65 | HD 视频标准 |
| CIE XYZ | E | 绝对色彩空间（设备无关） |
| CIE Lab | D50 | 感知均匀色彩空间 |
| ACEScg | D60 | 电影级工作色域 |

### 传输函数

`TransferFunction` 枚举描述了从线性光到编码值的映射（OETF/EOTF）：

```rust
pub enum TransferFunction {
    /// sRGB 分段曲线（sRGB / Display P3）
    SRgb,
    /// 纯线性（Linear sRGB）
    Linear,
    /// Gamma 幂函数，带参数
    Gamma { exponent: f64 },
    /// SMPTE ST 2084（PQ 曲线，用于 HDR）
    ST2084 {
        /// 峰值亮度（cd/m²），典型值 1000 / 4000 / 10000
        peak_luminance: f64,
    },
    /// Hybrid Log-Gamma（HLG，用于广播 HDR）
    HLG,
    /// L*
    LStar,
    /// 自定义查找表
    LUT { size: u32, values: Vec<f32> },
}
```

每个传输函数都实现了 `EOTF`（电光转换）和 `OETF`（光电转换）对：

```rust
impl TransferFunction {
    /// 电光转换：编码值 → 线性光
    pub fn eotf(&self, encoded: f64) -> f64;
    /// 光电转换：线性光 → 编码值
    pub fn oetf(&self, linear: f64) -> f64;
}
```

## 色彩转换管线

### ColorTransform 核心结构

色彩转换被建模为一个管线——一系列依次执行的阶段：

```rust
pub struct ColorTransform {
    stages: Vec<Box<dyn TransformStage>>,
    input_space: ColorSpaceDefinition,
    output_space: ColorSpaceDefinition,
    rendering_intent: RenderingIntent,
    quality: TransformQuality,
}
```

每个 `TransformStage` trait 代表一个可组合的转换步骤：

```rust
pub trait TransformStage: Send + Sync {
    fn name(&self) -> &'static str;
    fn process(&self, pixels: &mut [f32], count: usize);
    fn is_identity(&self) -> bool;
}
```

### 标准管线阶段

```mermaid
flowchart LR
    A[源像素] --> B[反编码<br/>EOTF]
    B --> C[源RGB → XYZ<br/>矩阵乘法]
    C --> D[XYZ → 目标RGB<br/>矩阵乘法]
    D --> E[编码<br/>OETF]
    E --> F[目标像素]

    B1[浮点归一化] --> A
    B1 --> B

    F --> G[色域映射<br/>如果目标色域较小]
```

标准管线的阶段序列：

1. **归一化**：将整数像素值转换为 `[0, 1]` 区间的 `f32`（如果源是整数格式）。
2. **反编码（EOTF）**：将编码值转换为线性光，应用源传输函数。
3. **色域转换**：通过矩阵乘法将线性 RGB 从源色域转换到 CIE XYZ，再转到目标色域的线性 RGB。
4. **编码（OETF）**：将线性光转换为编码值，应用目标传输函数。
5. **色域映射**（可选）：如果目标色域小于源色域，执行色域压缩。

### 管线融合优化

为了提高性能，连续的矩阵乘法和传输函数可以融合为单一操作：

```rust
impl ColorTransform {
    /// 尝试将管线编译为优化的执行路径
    pub fn optimize(&mut self) {
        // 1. 合并连续的矩阵乘法
        // 2. 合并连续的传输函数
        // 3. 生成逐像素的融合内核
        // 4. 如果可能，将管线降级为一次矩阵 + 一次 LUT 查找
        self.fused_pipeline = self.try_build_fused_pipeline();
    }
}
```

优化后的管线可能由单个自定义函数代替多个阶段的串行调用，大幅减少内存带宽消耗。

### 批量处理

`ColorTransform` 支持批量处理像素数据：

```rust
impl ColorTransform {
    /// 处理单个图像缓冲区
    pub fn process_image(&self, buffer: &mut ImageBuffer) -> Result<(), ColorError>;

    /// 处理内存中的像素数组
    pub fn process_slice(&self, pixels: &mut [f32], count: usize);

    /// 创建并行处理迭代器
    pub fn into_parallel(self) -> ParallelColorTransform;
}
```

`process_image` 方法会自动识别 `ImageBuffer` 的色彩空间标签，如果标签匹配则跳过不必要的转换步骤。

## 渲染意图

`RenderingIntent` 控制色彩空间转换时如何处理色域外颜色：

```rust
pub enum RenderingIntent {
    /// 感知：压缩整个色域以保持相对视觉关系
    Perceptual,
    /// 相对色度：剪切色域外颜色，适配白点
    RelativeColorimetric,
    /// 绝对色度：不适配白点，保持绝对色度值
    AbsoluteColorimetric,
    /// 饱和度：牺牲精确性以保持渲染饱和度
    Saturation,
}
```

PhotoPipeline 默认使用 `Perceptual` 意图，因为它能最大程度保持图像的视觉整体感。对于打印输出，默认为 `RelativeColorimetric`（带黑点补偿）。

## 色域映射

### GamutMapper trait

色域映射在源色域大于目标色域时执行，是多 module 扩展的接口：

```rust
pub trait GamutMapper: Send + Sync {
    fn name(&self) -> &'static str;
    fn map(&self, lab: &mut [f32], count: usize);
    fn reset(&mut self, src_gamut: &Gamut, dst_gamut: &Gamut);
}
```

### 内置映射策略

| 策略 | 描述 | 适用场景 |
|------|------|----------|
| `ClipMapper` | 简单裁剪超出色域的值 | 快速预览 |
| `SLLMapper` | 沿着色线的色域压缩（S-Lightness） | 通用高质量 |
| `HPMinDeMapper` | 最小色差映射 | 科学影像 |
| `LCLIPMapper` | 亮度和色度裁剪 | 标准输出 |
| `AdaptiveMapper` | 自动选择最佳策略 | 自动模式 |

### Gamut 计算

`Gamut` 结构体描述了一个色彩空间在 CIE Lab 或 CIE LCh 中的边界：

```rust
pub struct Gamut {
    /// 在 LCh 空间中的色域边界描述
    pub boundary: GamutBoundaryDescriptor,
    /// 内插查找表
    pub luts: GamutLUTs,
}
```

首次色域映射时，计算目标色域的完整边界描述并缓存。`GamutBoundaryDescriptor` 使用"扇形采样"（segment sampling）方法在每个色相角度的多个亮度层级上记录最大色度。

## 色彩外观模型

### CAM02 支持

对于 HDR 和宽色域管线，色彩外观模型（Color Appearance Model）是必要的：

```rust
pub struct CAM02 {
    viewing_conditions: ViewingConditions,
}

pub struct ViewingConditions {
    /// 适应场亮度 (cd/m²)，典型值 200
    pub adapting_luminance: f64,
    /// 背景相对亮度，典型值 20
    pub background_luminance: f64,
    /// 周围环境：平均 / 暗淡 / 黑暗
    pub surround: SurroundType,
    /// D 因子，适应度
    pub degree_of_adaptation: f64,
}
```

CAM02 将 CIE XYZ 转换为感知属性（明度、彩度、色调、色彩fulness等），使得在不同观察条件下的色彩匹配成为可能。

## ICC 配置支持

模块支持加载和解析 ICC 配置文件：

```rust
pub struct IccProfile {
    pub header: IccHeader,
    pub tag_table: HashMap<String, IccTag>,
    pub description: String,
    pub copyright: String,
}

impl IccProfile {
    /// 从文件加载 ICC 配置
    pub fn from_file(path: &Path) -> Result<Self, ColorError>;
    /// 将 ICC 配置解析为 ColorSpaceDefinition
    pub fn to_cs_definition(&self) -> Result<ColorSpaceDefinition, ColorError>;
    /// 从 ICC 配置创建色彩转换管线
    pub fn create_transform(&self, target: &ColorSpaceDefinition, intent: RenderingIntent) -> ColorTransform;
}
```

当 `ImageBuffer` 的 `ColorSpace` 是 `Custom(id)` 时，通过 `IccManager` 查找对应的 ICC 配置并动态构建转换管线。

## 并行处理

### 自动切片

批量色彩转换自动利用并行性：

- 如果像素数超过 `PARALLEL_THRESHOLD`（默认为 100,000），自动分割为多个块并行处理。
- 使用 `rayon` 的并行迭代器，线程数由 `RAYON_NUM_THREADS` 环境变量控制或由系统核心数决定。
- 每个线程内部使用本地缓冲区减少锁竞争。

```rust
impl ParallelColorTransform {
    pub fn process_image(&self, buffer: &mut ImageBuffer) -> Result<(), ColorError> {
        let chunks = self.split_into_chunks(buffer, NUM_THREADS);
        chunks.into_par_iter().for_each(|chunk| {
            self.transform.process_slice(chunk.pixels, chunk.count);
        });
        Ok(())
    }
}
```

## 与其他模块的交互

```mermaid
flowchart TD
    subgraph "imgcore-color"
        CSD[ColorSpaceDefinition]
        CT[ColorTransform]
        GM[GamutMapper]
        ICC[IccProfile / IccManager]
        CAM[CAM02]
    end

    subgraph "使用方"
        BUF[imgcore-buffer<br/>ImageBuffer]
        DAG[imgcore-dag<br/>算子节点]
        IO[imgcore-io<br/>解码/编码]
        SCHEMA[imgcore-schema<br/>WidgetKind::ColorSpace]
    end

    BUF -->|"读取 ColorSpace 标签"| CSD
    IO -->|"嵌入 ICC 配置"| ICC
    ICC -->|"动态创建"| CT
    CT -->|"处理"| BUF
    DAG -->|"色彩校正算子"| CT
    DAG -->|"色域映射请求"| GM
    SCHEMA -->|"用户选择色彩空间"| CSD

    DAG --> CAM
    BUF --> CAM
```

## 缓存策略

色彩转换管线和 ICC 解析结果是昂贵的资源，模块使用两级缓存：

1. **L1 缓存**：最近使用的 16 个 `ColorTransform` 实例（基于输入/输出空间 + 渲染意图的复合键），使用 `lru::LruCache`。
2. **L2 缓存**：解析后的 ICC 配置文件，使用 `Arc` 共享，跨模块重复使用。

缓存击穿的处理：如果缓存未命中，同步构建并插入，使用 `once_cell::sync::OnceCell` 机制确保并发场景下只构建一次。

## 错误处理

```rust
pub enum ColorError {
    ParseError { details: String },
    UnsupportedSpace { space: ColorSpace },
    UnsupportedTransferFunction { tf: TransferFunction },
    IccLoadFailed { path: String, reason: String },
    MissingIccProfile { id: u32 },
    GamutMapFailed { reason: String },
    TransformError { stage: &'static str, details: String },
}
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| 色彩空间定义与内置空间 | ~500 |
| 传输函数实现 | ~350 |
| ColorTransform 管线 | ~600 |
| 管线融合优化 | ~400 |
| 色域映射器 | ~700 |
| ICC 配置文件解析 | ~500 |
| CAM02 模型 | ~450 |
| 缓存与并行 | ~300 |
| 测试与基准 | ~600 |
| **合计** | **~4,400** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| sRGB ↔ Linear sRGB（10MP） | < 2 ms |
| sRGB ↔ ProPhoto（10MP） | < 5 ms |
| 色域映射（10MP，AdaptiveMapper） | < 20 ms |
| ICC 配置加载 + 解析 | < 10 ms |
| 管线缓存命中率（典型会话） | > 90% |
