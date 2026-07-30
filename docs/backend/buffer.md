# imgcore-buffer：像素数据与内存管理

## 概述

`imgcore-buffer` 是 PhotoPipeline 最底层的核心模块，负责像素数据的表示、存储和高效内存管理。该模块定义了整个图像处理管线的数据基础——`ImageBuffer` 结构体及其配套的像素类型系统、内存分配策略和缓冲区操作接口。

在 PhotoPipeline 的架构中，所有上游模块（解码器、色彩管理、DAG 算子、缩略图生成等）最终都操作 `ImageBuffer` 中的数据。因此，该模块的设计直接决定了整个应用的性能底限和内存安全特性。

## 核心类型系统

### PixelFormat 枚举

`PixelFormat` 是描述像素内存布局的核心枚举，涵盖了消费级和专业级成像所需的所有主流格式：

```rust
pub enum PixelFormat {
    // 8-bit 无符号整数格式
    U8x1,    // 灰度
    U8x2,    // 灰度 + Alpha
    U8x3,    // RGB
    U8x4,    // RGBA

    // 16-bit 无符号整数格式（高精度）
    U16x1,   // 灰度
    U16x3,   // RGB
    U16x4,   // RGBA

    // 16-bit 浮点格式（HDR）
    F16x3,   // RGB（半精度浮点）
    F16x4,   // RGBA

    // 32-bit 浮点格式（HDR / 中间处理）
    F32x1,   // 灰度
    F32x3,   // RGB
    F32x4,   // RGBA

    // 特殊格式
    U8BGR,   // BGR（OpenCV 互操作）
    U8BGRA,  // BGRA
    U32,     // 单通道 32-bit（深度图 / 掩码）
}
```

每个变体都关联了 `BytesPerPixel`、`Channels`、`BitDepth` 等元数据，通过 `impl PixelFormat` 上的常量方法暴露，避免运行时分支查找。

### ColorSpace 枚举

轻量级的色彩空间标识，用于标记缓冲区中的数据所处的色彩空间：

```rust
pub enum ColorSpace {
    SRgb,
    LinearSrgb,
    AdobeRgb,
    ProPhotoRgb,
    DisplayP3,
    Rec2020,
    Rec709,
    LinearRec2020,
    XYZ,
    Lab,
    Custom(u32),  // 自定义 ICC 配置文件哈希索引
}
```

`ColorSpace` 不存储实际的转换矩阵——它只是一个标签。实际的色彩转换逻辑在 `imgcore-color` 模块中实现。

## ImageBuffer 结构体

`ImageBuffer` 是整个管线的核心数据载体：

```rust
pub struct ImageBuffer {
    width: u32,
    height: u32,
    pixel_format: PixelFormat,
    color_space: ColorSpace,
    layout: MemoryLayout,
    data: BufferData,
    metadata: MetadataMap,
}
```

### 维度与格式

- `width` / `height`：以像素为单位的图像尺寸，上限为 65536（由 `MAX_DIMENSION` 常量定义）。
- `pixel_format`：每个像素的内存布局和数值精度。
- `color_space`：数据所处的色彩空间标签。

### 内存布局控制

`MemoryLayout` 枚举定义了缓冲区行与通道的排列方式：

```rust
pub enum MemoryLayout {
    /// 密集打包行，每行按像素连续排列
    Dense {
        row_stride: usize,  // 字节行跨度，>= width * bytes_per_pixel
    },
    /// 平面布局，每个通道独立区域连续存储
    Planar {
        plane_strides: [usize; 4], // 每平面的字节跨度
        plane_offsets: [usize; 4], // 每平面在数据中的起始偏移
    },
    /// 用户自定义步长
    Custom {
        row_stride: usize,
        plane_strides: [usize; 4],
        plane_offsets: [usize; 4],
    },
}
```

`Dense` 布局是默认选择，与绝大部分图像编解码器的输出格式一致。`Planar` 布局适用于 YUV 数据或科学计算中需要按通道独立处理的情形。`Custom` 允许外部模块以零拷贝方式包装第三方内存。

### 数据所有权

`BufferData` 枚举表达了缓冲区数据所有权的三种可能：

```rust
pub enum BufferData {
    /// 模块自有堆内存（由 Allocator 分配）
    Owned(Box<[u8]>),
    /// 借用的内存视图（零拷贝包装外部内存）
    Borrowed(&'a [u8]),
    /// 可变借用（允许就地修改外部内存）
    BorrowedMut(&'a mut [u8]),
    /// GPU 显存句柄（预留，未来 CUDA/Metal 支持）
    DeviceMemory(DeviceHandle),
}
```

这种设计使得 `ImageBuffer` 既能作为独立的内存拥有者，又能零成本地包装解码器输出的原始内存甚至是 mmap 文件映射。设备内存变体为未来的 GPU 加速管线预留了扩展点。

## 内存管理策略

### 分配器抽象

`ImageBuffer` 不直接调用 `std::alloc`，而是通过 `Allocator` trait 进行内存分配：

```rust
pub trait Allocator {
    fn allocate(&self, layout: std::alloc::Layout) -> Result<NonNull<u8>, AllocError>;
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: std::alloc::Layout);
}
```

默认实现是 `HeapAllocator`，使用标准堆分配。还有 `AlignedAllocator`（用于 SIMD 对齐要求）和 `ArenaAllocator`（用于批量短生命周期缓冲区的场景）。算子和插件可以提供自定义分配器以控制内存策略。

### 对齐保证

对于 `U8x3`/`U8x4` 之外的格式，缓冲区行首地址保证 16 字节对齐，以满足 SSE/AVX 和 NEON 指令的加载要求。行跨度也填充到对齐边界。对齐策略通过 `AlignmentPolicy` 配置：

```rust
pub enum AlignmentPolicy {
    Standard,   // 16 字节对齐
    Strict(u32), // 自定义对齐（必须是 2 的幂）
    Compact,     // 不对齐，尽量紧凑
}
```

### 引用计数与写时复制

`ImageBuffer` 实现了 `Clone`，但在不修改数据的情况下共享底层内存。`Clone` 的语义是：

1. 增加内部原子引用计数，返回指向同一内存的新 `ImageBuffer`。
2. 当通过 `make_mut()` 获取可变引用时，若引用计数 > 1，则触发实际的内存复制（COW）。
3. 只读操作（如 `get_pixel`、`as_slice`）不会触发复制。

```rust
impl ImageBuffer {
    pub fn make_mut(&mut self) -> &mut Self {
        if self.data.ref_count() > 1 {
            let new_data = self.allocate_fresh_data();
            new_data.copy_from_slice(self.data.as_slice());
            self.data = new_data;
        }
        self
    }
}
```

这种设计对于 DAG 管线特别重要——一个节点的输出可能被多个下游节点引用，但只有一个节点需要写入时才会发生复制。

### 内存池化

对于频繁分配和释放的同尺寸缓冲区（如实时预览管道中的 1080p 帧），`BufferPool` 提供了复用机制：

```rust
pub struct BufferPool {
    pool: Vec<Box<[u8]>>,
    buffer_size: usize,
    allocation_count: AtomicU64,
    reuse_count: AtomicU64,
}
```

`BufferPool::acquire()` 尝试从池中取回已释放的缓冲区，只有在池为空时才触发新的分配。`BufferPool::release()` 将使用完的缓冲区归还池中。通过 `reuse_count / allocation_count` 可以计算复用率，帮助调优池大小。

## 像素数据操作

### 像素级访问

```rust
impl ImageBuffer {
    /// 获取指定坐标的像素（不进行边界检查）
    pub unsafe fn pixel_unchecked(&self, x: u32, y: u32) -> PixelRef<'_>;

    /// 获取指定坐标的像素（边界检查版本）
    pub fn pixel(&self, x: u32, y: u32) -> Result<PixelRef<'_>, OutOfBounds>;

    /// 设置指定坐标的像素
    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: &[f32]) -> Result<(), Error>;
}
```

`PixelRef` 是一个智能引用类型，解析了 `PixelFormat` 和 `MemoryLayout`，提供类型感知的像素读写接口：

```rust
impl PixelRef<'_> {
    pub fn channels(&self) -> u32;
    pub fn as_f32s(&self) -> [f32; 4];  // 所有值归一化到 [0, 1] 或 [-1, 1]
    pub fn as_u8s(&self) -> [u8; 4];    // 转换为 8-bit 值
    pub fn set_from_f32s(&mut self, values: &[f32]);
}
```

`as_f32s` 方法将任何格式的像素统一转换为 `[f32; 4]`，这是处理管线内部的标准交换格式。从 `F16x3` 或 `U16x4` 等不同的源格式读取时，会自动进行正确的位转换和归一化。

### 区域操作

```rust
impl ImageBuffer {
    /// 返回一个子区域的可变视图
    pub fn sub_region(&mut self, rect: Rect) -> Result<SubRegion<'_>, OutOfBounds>;

    /// 将源缓冲区复制到当前缓冲区的指定位置
    pub fn blit_from(&mut self, src: &ImageBuffer, pos: (u32, u32)) -> Result<(), Error>;

    /// 用指定颜色填充区域
    pub fn fill_rect(&mut self, rect: Rect, color: &[f32]) -> Result<(), Error>;
}
```

`SubRegion` 是一个借用视图，允许在不复制数据的情况下操作大图的局部区域。这在缩略图裁剪、局部编辑等场景中非常有用。

### 转换与重映射

```rust
impl ImageBuffer {
    /// 转换像素格式（如 U8x3 -> F32x4）
    pub fn convert_format(&self, target: PixelFormat) -> Result<ImageBuffer, Error>;

    /// 就地转换像素格式（仅当尺寸兼容时）
    pub fn convert_format_in_place(&mut self, target: PixelFormat) -> Result<(), Error>;

    /// 调整大小（使用指定的插值算法）
    pub fn resize(&self, width: u32, height: u32, interp: Interpolation) -> ImageBuffer;

    /// 翻转（水平或垂直）
    pub fn flip(&self, direction: FlipDirection) -> ImageBuffer;

    /// 旋转（90/180/270 度）
    pub fn rotate(&self, angle: RotationAngle) -> ImageBuffer;
}
```

这些操作都遵循"输入不可变，输出是新缓冲区"的原则（COW 优化会在底层处理内存复用）。

## 内存安全设计

### 运行时边界检查

在调试构建中，所有像素访问都在索引写入底层内存之前经过边界检查和安全断言。发布构建中，`pixel_unchecked` 路径完全消除边界检查，用于性能关键路径。

### 数据污染检测

调试模式下，新分配的缓冲区用 `0xDC` 字节填充（"死填"模式），释放的缓冲区用 `0xFD` 填充。这有助于捕获未初始化的读取和释放后使用（use-after-free）的 bug。

## 性能优化技术

### SIMD 加速的关键操作

以下操作通过条件编译实现了 SIMD 加速（x86: SSE2/AVX2/AVX-512，ARM: NEON/SVE）：

| 操作 | SIMD 加速比 |
|------|-------------|
| `convert_format` (U8x3 -> F32x4) | ~6x |
| `fill_rect` | ~8x |
| 行复制 | ~10x |
| 格式转换 + 伽马校正组合 | ~5x |
| 逐像素运算（归一化等） | ~4x |

### 延迟计算

`ImageBuffer` 支持在元数据中记录挂起的操作链：

```rust
pub struct PendingOp {
    kind: OpKind,
    params: Vec<f32>,
}
```

只有当数据被真正读取时，这些挂起操作才会被执行。这种"写时计算"策略使得连续的对同一缓冲区的多次格式转换可以合并为一次执行。

## 与其他模块的交互

```mermaid
flowchart TD
    subgraph "image-buffer 核心层"
        IB[ImageBuffer]
        PF[PixelFormat]
        CS[ColorSpace]
        ML[MemoryLayout]
        ALLOC[Allocator Trait]
        POOL[BufferPool]
    end

    subgraph "消费者模块"
        IO[imgcore-io<br/>解码器写入缓冲区]
        COLOR[imgcore-color<br/>读取并转换色域]
        DAG[imgcore-dag<br/>算子读写缓冲区]
        THUMB[imgcore-thumb<br/>读取缓冲区生成缩略图]
        TASKS[imgcore-tasks<br/>任务传递缓冲区所有权]
    end

    IO -->|"解码 → allocate()\n写入像素"| IB
    IB -->|"as_slice()\n转换格式"| COLOR
    DAG -->|"pixel() / set_pixel()\nsub_region()"| IB
    THUMB -->|"resize()\nconvert_format()"| IB
    TASKS -->|"Send + Sync\nArc<ImageBuffer>"| IB
    ALLOC --> POOL
    POOL -->|"acquire / release"| IB
```

## 错误处理

缓冲区操作使用 `Result` 类型返回明确的错误信息：

```rust
pub enum BufferError {
    InvalidDimensions { width: u32, height: u32, max: u32 },
    OutOfBounds { x: u32, y: u32, bounds: Rect },
    AllocationFailed { requested: usize, reason: String },
    FormatMismatch { expected: PixelFormat, actual: PixelFormat },
    LayoutMismatch { details: String },
    DataNotOwned { operation: &'static str },
}
```

所有错误都实现了 `std::error::Error` 和 `Send + Sync`，确保可以跨线程边界传播。

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| `PixelFormat` 定义 + impl | ~300 |
| `ImageBuffer` 核心结构 + impl | ~800 |
| 像素访问（`pixel`/`set_pixel`） | ~400 |
| 区域操作（`sub_region`/`blit`） | ~300 |
| 转换操作 | ~500 |
| 分配器 + 内存池 | ~350 |
| SIMD 内核（条件编译） | ~600 |
| 测试与基准 | ~800 |
| **合计** | **~4,050** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 16MP RGBA 缓冲区分配 | < 0.5 ms |
| 全帧格式转换（U8x3 → F32x4） | < 8 ms |
| 逐像素读取（4000x3000 全帧） | < 15 ms |
| 内存复用命中率（预览管线） | > 95% |
| COW 触发率（典型 DAG） | < 5% |
