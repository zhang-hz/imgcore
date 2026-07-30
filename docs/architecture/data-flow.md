# 数据流

> 本文档追踪一张照片从磁盘加载到最终导出/预览的完整数据路径，涵盖解码、管线处理、缓存、预览刷新和导出输出等关键阶段。

## 全景数据流

一张 RAW 照片从磁盘到屏幕显像，经历以下主要阶段：

```mermaid
flowchart LR
    subgraph Load["加载阶段"]
        A["磁盘<br/>(RAW/JPEG/PNG/TIFF)"]
        B["imgcore-io<br/>解码引擎"]
        C["ImageF32<br/>(f32 RGBA)"]
        D["MetaDataBag<br/>(EXIF/XMP/GPS)"]
    end

    subgraph Process["处理阶段"]
        E["DAG 管线<br/>(节点图)"]
        F["每个节点执行<br/>process()"]
        G["输出 ImageF32"]
    end

    subgraph Preview["预览阶段"]
        H["预览缩放<br/>适配窗口"]
        I["Tauri 事件<br/>推送前端"]
        J["WebView 渲染<br/><canvas>"]
    end

    subgraph Cache["缓存阶段"]
        K["缩略图 LRU<br/>(imgcore-thumb)"]
        L["节点输出缓存<br/>(imgcore-dag LRU)"]
    end

    subgraph Export["导出阶段"]
        M["用户触发导出"]
        N["格式编码<br/>JPEG/PNG/TIFF"]
        O["写入磁盘"]
    end

    A --> B
    B --> C
    B --> D
    C --> E
    E --> F
    F --> G
    G --> H
    H --> I
    I --> J
    C -.->|"异步"| K
    F -.->|"缓存"| L
    G --> M
    M --> N
    N --> O

    style A fill:#f9f,color:#333
    style J fill:#1a73e8,color:#fff
    style O fill:#34a853,color:#fff
```

## 阶段一：文件加载与解码

### 调用链路

```
前端 invoke("files.read", { fileId })
  → Tauri 命令路由
    → AppStateHandle.state.lookup(fileId)
      → Registry.read(&path)
        → 格式检测 (文件魔数)
          → 匹配解码器
            → 解码原始像素
            → 归一化到 f32
            → 提取元数据
```

### 格式检测与解码

`imgcore-io` 使用功能特性门控（feature gate）条件编译不同格式的解码器：

| 格式 | Cargo Feature | 后端库 | 状态 |
|------|-------------|--------|------|
| RAW (CR3/NEF/ARW) | `raw` | libraw-rs | 实现 |
| JPEG | `std` | image crate | 实现 |
| PNG | `std` | image crate | 实现 |
| TIFF | `std` | image crate | 实现 |
| WebP | `std` | image crate | 实现 |
| JPEG XL | `jxl` | jpegxl-rs | 实现 |
| AVIF | `avif` | ravif | 实现 |
| HEIF | `heif` | libheif-rs | 实现 |

解码器的注册表模式（`IoRegistry`）允许在运行时查询和选择解码器：

```rust
// IoRegistry 持有格式映射表
pub struct IoRegistry {
    decoders: HashMap<FormatHint, Box<dyn Decoder>>,
    encoders: HashMap<FormatHint, Box<dyn Encoder>>,
}

// 每个解码器实现 Decoder trait
pub trait Decoder: Send + Sync {
    fn decode(&self, reader: &mut dyn Read) -> Result<(ImageF32, MetaDataBag)>;
}
```

### 像素数据表示

解码后的像素被归一化为 **ImageF32**——核心像素数据结构：

```
ImageF32
├── data: AlignedVec<f32>    // RGBA interleaved, 64-byte aligned
├── width: u32
├── height: u32
├── color_space: ColorSpaceTag  // sRGB / AdobeRGB / ProPhoto / Linear
└── icc_profile: Option<Vec<u8>>

// 内存布局 (4 channels × h × w):
// [R0, G0, B0, A0, R1, G1, B1, A1, ...]
```

设计选择：
- **f32 精度**：所有内部处理使用 32 位浮点，避免 8-bit 的量化损失和 16-bit 的精度过渡问题。输出时再量化到目标位深。
- **RGBA interleaved**：交错布局提升缓存局部性，大多数算子同时读取所有通道。
- **64 字节对齐**：对齐到缓存行，为 SIMD 优化做准备。
- **写时复制 (CoW)**：`ImageF32` 通过 `Arc` 实现共享，只在需要修改时克隆。

### 元数据提取

解码同时提取元数据到 `MetaDataBag`：

```
MetaDataBag
├── exif: Option<ExifData>
│   ├── camera: (make, model, serial)
│   ├── exposure: (shutter, aperture, iso)
│   ├── lens: (model, focal_length, aperture)
│   └── timestamp: DateTime
├── xmp: Option<XmpData>
│   ├── rating: u8
│   ├── keywords: Vec<String>
│   ├── adjustments: Vec<EditState>
│   └── creator: String
├── gps: Option<GpsData>
│   ├── latitude: f64
│   ├── longitude: f64
│   ├── altitude: Option<f64>
│   └── reverse_geocode: Option<Address>
└── embedded_icc: Option<IccProfile>
```

## 阶段二：DAG 管线处理

### 管线模型

`imgcore` 的编辑管线使用**有向无环图 (DAG)** 而非传统的线性管线。每个节点是一个图像算子，边代表数据流向。

```mermaid
flowchart TB
    INPUT["Input 节点<br/>(原始图像)"] --> A["Crop<br/>裁切"]
    INPUT --> B["Exposure<br/>曝光"]
    B --> C["ToneCurve<br/>色调曲线"]
    A --> D["Levels<br/>色阶"]
    C --> E["ColorBalance<br/>色彩平衡"]
    D --> E
    E --> F["Sharpen<br/>锐化"]
    F --> OUTPUT["Output 节点<br/>(最终输出)"]
```

### 节点执行

DAG 引擎 (`imgcore-dag`) 采用**拓扑排序 + 分层并行**的执行策略：

```
Algorithm: evaluate_graph
1. 拓扑排序节点 → 得到执行序列
2. 分组为并行层级 (parallel layers)
   - 同一层的节点没有依赖关系，可以并行执行
3. 逐层执行:
   a. 检查节点输出缓存 (LRU cache hit → 跳过)
   b. 调用节点 process(input_images) → output_image
   c. 将 output_image 写入缓存
   d. 传递 output_image 给下游节点
4. 返回 Output 节点的结果
```

```mermaid
sequenceDiagram
    participant S as Scheduler
    participant G as Graph
    participant C as NodeCache (LRU)
    participant N1 as Node A (Crop)
    participant N2 as Node B (Exposure)
    participant N3 as Node C (ToneCurve)
    participant N4 as Node D (Levels)
    participant N5 as Node E (ColorBalance)
    participant N6 as Node F (Sharpen)

    Note over S,N6: 拓扑排序: A/B → C/D → E → F
    Note over S,N6: 层级 0: A, B (并行)
    S->>G: topo_sort()
    S->>C: cache_lookup(A)
    C-->>S: miss
    S->>+N1: process(input_image)
    S->>+N2: process(input_image)
    N1-->>-S: cropped_image
    N2-->>-S: exposed_image
    S->>C: cache_store(A, cropped_image)
    S->>C: cache_store(B, exposed_image)

    Note over S,N6: 层级 1: C, D (并行)
    S->>C: cache_lookup(C)
    C-->>S: miss
    S->>+N3: process(exposed_image)
    S->>+N4: process(cropped_image)
    N3-->>-S: curve_image
    N4-->>-S: levels_image

    Note over S,N6: 层级 2: E
    S->>+N5: process(curve_image, levels_image)
    N5-->>-S: balanced_image

    Note over S,N6: 层级 3: F
    S->>+N6: process(balanced_image)
    N6-->>-S: sharpened_image

    Note over S,N6: 完成
    S-->>S: return output_image
```

### 算子 SDK 契约

每个算子必须实现以下接口：

```rust
pub trait ImageOp: Send + Sync {
    /// 算子唯一标识
    fn id(&self) -> &str;

    /// 执行图像处理
    fn process(&self, ctx: &OpContext, inputs: &[MemoryInput]) -> Result<MemoryOutput>;

    /// 参数 Schema 描述
    fn param_schema(&self) -> ParamSchema;

    /// 显示名称 (本地化)
    fn display_name(&self) -> &str;
}
```

**纯函数约束**：`process()` 必须是纯函数。给定相同的输入和参数，必须输出相同的结果。无副作用、无外部状态依赖。这保证了：
- DAG 缓存的安全性（缓存命中可以跳过执行）
- 撤销/重做的确定性（撤销只需恢复参数）
- 批处理的可复现性

### 内存管理策略

```
Input Image (Arc<ImageF32>)
    │
    ├── 单持有者 → 就地修改 (零拷贝)
    │   └── process() 直接写入输入 buffer
    │
    ├── 多持有者 → 写时复制 (CoW)
    │   └── Arc::make_mut() → 克隆 → 修改
    │
    └── 缓存命中 → 直接返回缓存 (零拷贝)
        └── Arc 引用计数增加
```

## 阶段三：预览

### 预览更新流程

当用户在 UI 中调整参数时，预览需要实时更新。流程如下：

```mermaid
sequenceDiagram
    participant U as 用户
    participant F as 前端 UI
    participant S as Tauri Shell
    participant E as DAG 引擎
    participant C as 节点缓存

    U->>F: 拖动曝光滑块 (0.5 → 0.8)
    F->>F: usePipelineStore 更新参数
    F->>S: invoke("pipeline.set_params", { nodeId, params })
    S->>E: Scheduler.set_param(node, params)
    note over E: 仅重新计算受影响的子树
    E->>C: invalidate_subtree(node)
    E->>E: evaluate(invalidated_nodes)
    E-->>S: output_image
    S->>S: 缩放预览到窗口大小
    S--)F: emit("PreviewUpdated", { imageId })
    F->>F: useAppEvents 收到事件
    F->>F: 将图像数据渲染到 <canvas>
    F-->>U: 屏幕显示更新
```

### 智能消抖 (Smart Debounce)

参数调整触发预览更新时，需要消抖以避免过度计算：

```
参数变更
  → 启动 16ms 消抖计时器 (≈ 60fps 一帧)
  → 计时器内新变更 → 重置计时器
  → 计时器到期 → 触发 DAG 评估
```

消抖逻辑集成在 `imgcore-dag` 的 `Debouncer` 类型中，与 `Scheduler` 协作：

```
Scheduler
├── evaluate()         — 完整图求值
├── evaluate_subtree() — 仅重算受影响节点
├── set_param()        — 设置节点参数并失效子树
└── Debouncer
    ├── debounce(delay_ms, callback)
    └── flush()        — 立即执行待处理的评估
```

### 预览缩放

DAG 输出是原始分辨率的 ImageF32，但预览需要缩放到 WebView 窗口大小。缩放由 Shell 层执行：

1. DAG 输出 `ImageF32`（例如 6000×4000）
2. Shell 计算目标尺寸（例如 1920×1200）
3. 使用 Lanczos 或 Bilinear 下采样
4. 将缩小的图像编码为 base64 或通过共享内存传递
5. 前端在 `<canvas>` 上绘制

## 阶段四：缩略图缓存

### 缩略图生成

缩略图路径与主加载路径分离，支持异步批量生成：

```mermaid
flowchart LR
    A["文件列表"] --> B{"缩略图缓存<br/>(LRU)"}
    B -->|"命中"| C["返回缓存"]
    B -->|"未命中"| D["异步生成任务"]
    D --> E["imgcore-thumb<br/>生成器"]
    E --> F["解码 (缩小尺寸)"]
    F --> G["写入 LRU 缓存"]
    G --> C
    G --> H["Tauri 事件<br/>ThumbnailReady"]
    H --> I["前端更新 UI"]
```

### 四级尺寸

| 尺寸等级 | 最大边长 | 用途 |
|---------|---------|------|
| Tiny | 64px | 文件浏览器图标 |
| Small | 256px | 缩略图面板 grid |
| Medium | 512px | 缩略图面板 detail |
| Large | 1024px | 预览占位 |

### LRU 缓存配置

```
ThumbnailCache
├── capacity: 500 条目 (默认)
├── eviction: LRU (最近最少使用)
├── key: (file_id, ThumbnailSize) → SharedImage
├── backing: HashMap<CacheKey, Arc<ImageF32>>
└── concurrency: parking_lot::Mutex
```

## 阶段五：导出

### 导出流程

用户触发导出时，流程如下：

```mermaid
sequenceDiagram
    participant U as 用户
    participant F as 前端
    participant S as Shell
    participant T as 批处理调度器
    participant D as DAG 引擎
    participant I as imgcore-io (编码器)

    U->>F: 设置导出参数 (格式/质量/路径)
    U->>F: 点击 "导出"
    F->>S: invoke("batch.start", { presetId: preset, fileIds: files, outputDir })
    S->>T: BatchScheduler.run()
    
    T->T: 创建 BatchTask 队列
    
    par 并行处理每张照片
        T->>D: evaluate(preset.pipeline, input_image)
        D-->>T: output_image (f32 RGBA)
        T->>T: 应用输出变换 (颜色空间转换)
        T->>I: encode(output_image, format)
        I-->>T: bytes
        T->>T: 写入磁盘文件
    end

    T--)S: emit("BatchProgress", { ... })
    S--)F: AppEvent::BatchProgress
    F->>F: useBatchStore 更新进度

    Note over T,I: 所有照片处理完成
    T-->>S: return
    S--)F: emit("StateChanged", { stateKind: "batch_complete" })
```

### 输出变换

导出前对 DAG 输出进行一系列后处理变换：

```
Output Image (f32, Linear)
  → Gamut Mapping (色域映射)
  → Tone Mapping (色调映射，HDR→SDR)
  → Color Space Conversion (ProPhoto→sRGB)
  → Bit Depth Quantization (f32→u8/u16)
  → Encoding (JPEG/PNG/TIFF)
  → EXIF/XMP Embedding (保留元数据)
  → CRC/Checksum (可选校验和)
```

### 批量导出并发模型

```
BatchScheduler
├── max_concurrent: 4 (默认，可配置)
├── task_queue: Vec<BatchTask>
├── active_tasks: Vec<JoinHandle<Result>>
├── cancel_token: Arc<AtomicBool>
└── progress_channel: tokio::sync::watch<BatchProgress>

每个 BatchTask 包含:
├── file_id: Uuid
├── input_path: PathBuf
├── output_path: PathBuf
├── preset: Arc<Preset>
└── retry_count: u8
```

并发控制通过 `tokio::semaphore` 实现，限制同时解码/处理的文件数量，避免内存压力。

## 完整数据路径总结

```mermaid
flowchart TB
    DISK["磁盘文件<br/>RAW/JPEG/PNG/TIFF/..."]

    DECODE["imgcore-io 解码<br/>格式检测 → 解码 → 归一化 f32"]

    META["元数据提取<br/>EXIF → XMP → GPS → ICC"]

    INPUT["Input 节点<br/>ImageF32 + MetaDataBag"]

    PIPELINE["DAG 管线<br/>Crop → Exposure → ToneCurve<br/>→ Levels → ColorBalance → Sharpen"]

    CACHE["节点缓存 LRU<br/>缓存中间输出"]

    PREVIEW["预览渲染<br/>缩放 → 编码 → WebView <canvas>"]

    EXPORT["导出<br/>后处理变换 → 编码 → 磁盘"]

    THUMBNAIL["缩略图缓存<br/>异步生成 → LRU 缓存 → UI 展示"]

    DISK --> DECODE
    DECODE --> META
    DECODE --> INPUT
    META --> INPUT
    INPUT --> PIPELINE
    PIPELINE -.-> CACHE
    PIPELINE --> PREVIEW
    PIPELINE --> EXPORT
    INPUT -.-> THUMBNAIL
    EXPORT --> DISK

    style DISK fill:#f9f,color:#333
    style PREVIEW fill:#1a73e8,color:#fff
    style EXPORT fill:#34a853,color:#fff
```

### 每阶段数据量参考

| 阶段 | 数据表示 | 典型大小 (2400万像素) | 说明 |
|------|---------|---------------------|------|
| 磁盘 | RAW | 30-60 MB | 相机原始数据 |
| 解码 | ImageF32 | ~275 MB | 6000×4000 × 4 channels × 4 bytes |
| DAG | ImageF32 (共享) | ~275 MB (未复制) | CoW 共享，仅修改时克隆 |
| 预览 | 缩放后 ImageF32 | ~10 MB | 缩放至 1920×1200 |
| 缩略图 | Tiny/Small | 0.1-1 MB | 各尺寸独立缓存 |
| 导出 | JPEG/TIFF | 5-50 MB | 依据格式和质量设置 |

### 关键性能指标

| 指标 | 目标值 | 测量方法 |
|------|-------|---------|
| 单图解码时间 | < 500ms (24MP RAW) | criterion benchmark |
| DAG 单节点执行 | < 10ms (1920×1080) | criterion benchmark |
| 预览更新延迟 | < 33ms (> 30fps) | 前端帧率测量 |
| 批量导出吞吐 | > 60 张/分钟 (24MP→JPEG) | E2E benchmark |
| 缩略图生成 | < 100ms/张 | criterion benchmark |
| 内存峰值 | < 2GB (10 张文件) | 内存 profiler |

---

*本文档与代码同步更新。数据流实现细节请参考对应 crate 的源码。*
