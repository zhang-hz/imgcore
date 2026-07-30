# imgcore-ops-builtin / imgcore-ops-sdk：算子系统

## 概述

`imgcore-ops` 是 PhotoPipeline 的图像处理算子系统，分为两个子包：

- **`imgcore-ops-builtin`**：内置算子集合，包含 PhotoPipeline 开箱即用的所有图像处理功能。这些算子覆盖了照片编辑的核心需求：曝光调整、色彩校正、裁剪旋转、局部调整、滤镜效果等。
- **`imgcore-ops-sdk`**：算子开发工具包，定义了 `Operator` trait 以及开发自定义算子所需的辅助工具和宏。插件的开发者使用 SDK 开发新算子，然后通过 `imgcore-plugin` 模块加载到运行时。

两个子包共享同一套 trait 定义，内置算子和插件算子都遵循相同的接口规范，在 DAG 引擎中无差别对待。

## 核心 Trait：Operator

所有算子（内置和插件）必须实现 `Operator` trait：

```rust
#[async_trait]
pub trait Operator: Send + Sync {
    /// 返回算子的唯一标识符
    fn id(&self) -> OperatorId;

    /// 返回算子的显示名称
    fn name(&self) -> &'static str;

    /// 返回算子的类别
    fn category(&self) -> OperatorCategory;

    /// 返回算子接受的输入端口定义
    fn inputs(&self) -> Vec<PortDefinition>;

    /// 返回算子产生的输出端口定义
    fn outputs(&self) -> Vec<PortDefinition>;

    /// 返回算子的参数 Widget 定义
    fn parameters(&self) -> Vec<Widget>;

    /// 执行算子
    async fn execute(&self, ctx: &ExecutionContext) -> Result<OperatorOutput, OperatorError>;

    /// 预览（快速执行，用于实时预览）
    async fn preview(&self, ctx: &ExecutionContext) -> Result<OperatorOutput, OperatorError>;

    /// 返回算子的版本号
    fn version(&self) -> SemVer;

    /// 资源需求估计（供调度器使用）
    fn resource_estimate(&self, input: &ResourceInput) -> ResourceRequirement;
}
```

### OperatorCategory

算子分类用于在 UI 中组织算子面板：

```rust
pub enum OperatorCategory {
    /// 基础调整（曝光、亮度、对比度）
    Basic,
    /// 色调调整（色温、色调、HSL）
    Tone,
    /// 色彩调整（曲线、色阶、色彩平衡）
    Color,
    /// 细节调整（锐化、降噪）
    Detail,
    /// 局部调整（渐变滤镜、径向滤镜、调整笔刷）
    Local,
    /// 几何变换（裁剪、旋转、透视校正）
    Transform,
    /// 滤镜与效果（模糊、风格化、HDR）
    Filter,
    /// 元数据与标记（水印、注释）
    Metadata,
    /// 自定义（插件算子使用）
    Custom(String),
}
```

### ExecutionContext

执行上下文向算子传递输入数据和运行时信息：

```rust
pub struct ExecutionContext<'a> {
    /// 输入端口的连接数据
    pub inputs: HashMap<PortId, PortData>,

    /// 算子参数值（已通过 Widget 校验）
    pub params: HashMap<String, Value>,

    /// 全局资源管理器
    pub resources: &'a ResourceManager,

    /// 内存预算（允许使用的最大字节数）
    pub memory_budget: usize,

    /// 当前节点在 DAG 中的上下文信息
    pub node_context: NodeContext,

    /// 进度报告回调
    pub progress: ProgressSender,

    /// 取消令牌
    pub cancellation: CancellationToken,
}

pub enum PortData {
    Image(ImageBuffer),
    Mask(ImageBuffer),
    Value(Value),
    Metadata(ImageMetadata),
}
```

### OperatorOutput

执行结果：

```rust
pub struct OperatorOutput {
    pub outputs: HashMap<PortId, PortData>,
    pub metrics: ExecutionMetrics,
}

pub struct ExecutionMetrics {
    pub duration: Duration,
    pub peak_memory: usize,
    pub pixel_ops: u64,      // 处理的像素数
    pub gpu_used: bool,
}
```

## 预览 vs 完整执行

每个算子必须实现 `execute` 和 `preview` 两个方法。`preview` 应当返回一个低分辨率或快速处理版本的结果，用于实时交互场景。约定如下：

- `preview` 应当在输入图像分辨率超过 `PREVIEW_MAX_DIM`（默认 1920px）时，先将输入降采样到该尺寸再处理。
- `execute` 必须在完整分辨率下处理。
- 如果算子不支持降采样预览（如某些局部滤镜），`preview` 可以等效于 `execute`。

## 内置算子清单

`imgcore-ops-builtin` 包含以下算子（按类别分组）：

### 基础调整

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:exposure` | 曝光 | 调整整体曝光量 | `ev: Slider[-5, +5, 0.1]` |
| `builtin:brightness` | 亮度 | 调整亮度 | `amount: Slider[-100, 100]` |
| `builtin:contrast` | 对比度 | 调整对比度 | `amount: Slider[-100, 100]` |
| `builtin:shadows_highlights` | 阴影/高光 | 独立调整阴影和高光 | `shadows: Slider[-100, 100]`, `highlights: Slider[-100, 100]` |
| `builtin:whites_blacks` | 白场/黑场 | 设置黑白场 | `whites: Slider[-100, 100]`, `blacks: Slider[-100, 100]` |

### 色调调整

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:white_balance` | 白平衡 | 色温和色调调整 | `temp: Slider[2000, 50000, 5500]`, `tint: Slider[-100, 100]` |
| `builtin:hsl` | HSL | 色相/饱和度/明度独立调整 | `hue: Slider[-180, 180]` x 8色, `sat: Slider[-100, 100]` x 8色, `lum: Slider[-100, 100]` x 8色 |
| `builtin:color_balance` | 色彩平衡 | 阴影/中间调/高光色彩偏移 | `shadows: ColorWheel`, `midtones: ColorWheel`, `highlights: ColorWheel` |
| `builtin:split_toning` | 分离色调 | 高光和阴影不同着色 | `highlight_hue: Dial[0, 360]`, `shadow_hue: Dial[0, 360]`, `balance: Slider[-100, 100]` |

### 色彩调整

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:curve` | 色调曲线 | 调整 RGB 通道的色调曲线 | `curve: CurveEditor` x 4 (RGB/R/G/B) |
| `builtin:levels` | 色阶 | 输入/输出色阶调整 | `in_black: Slider`, `in_gamma: Slider`, `in_white: Slider`, `out_black: Slider`, `out_white: Slider` |
| `builtin:vibrance` | 自然饱和度 | 智能饱和度调整 | `amount: Slider[0, 100]` |
| `builtin:saturation` | 饱和度 | 统一饱和度调整 | `amount: Slider[-100, 100]` |
| `builtin:color_lookup` | 颜色查找 | LUT 映射 | `lut: FileSelector`(.cube/.3dl) |

### 细节调整

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:sharpen` | 锐化 | 非锐化掩模 | `amount: Slider[0, 200]`, `radius: Slider[0.5, 5, 1]`, `threshold: Slider[0, 10]` |
| `builtin:denoise` | 降噪 | 亮度/色度降噪 | `luminance: Slider[0, 100]`, `chroma: Slider[0, 100]`, `detail: Slider[0, 100]` |
| `builtin:clarity` | 清晰度 | 局部对比度增强 | `amount: Slider[-100, 100]`, `radius: Slider[1, 50]` |
| `builtin:dehaze` | 去雾 | 去除雾霾效果 | `amount: Slider[0, 100]` |

### 几何变换

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:crop` | 裁剪 | 图像裁剪 | `rect: RectSelector`, `aspect_ratio: Select` |
| `builtin:rotate` | 旋转 | 自由旋转 | `angle: Dial[-180, 180]`, `auto_crop: Switch` |
| `builtin:flip` | 翻转 | 水平/垂直翻转 | `direction: Select["horizontal", "vertical"]` |
| `builtin:perspective` | 透视校正 | 四点透视校正 | `corners: PointSelector x 4` |
| `builtin:lens_correction` | 镜头校正 | 畸变/色差校正 | `distortion: Slider[-100, 100]`, `chromatic: Slider[0, 100]` |

### 滤镜与效果

| 算子 ID | 名称 | 描述 | 关键参数 |
|---------|------|------|----------|
| `builtin:gaussian_blur` | 高斯模糊 | 高斯模糊滤镜 | `radius: Slider[0.5, 50]` |
| `builtin:noise` | 添加颗粒 | 模拟胶片颗粒 | `amount: Slider[0, 100]`, `size: Slider[0, 100]`, `roughness: Slider[0, 100]` |
| `builtin:vignette` | 暗角 | 边缘暗角效果 | `amount: Slider[-100, 100]`, `feather: Slider[0, 100]`, `roundness: Slider[0, 100]` |
| `builtin:grain` | 胶片颗粒 | 胶片颗粒模拟 | `amount: Slider[0, 100]`, `size: Slider[0, 10]` |

## 算子执行生命周期

```mermaid
flowchart TD
    A[算子被选中] --> B[收集上游输入]
    B --> C[解析参数值]
    C --> D{validate() 通过?}
    D -->|否| E[返回 ValidationError]
    D -->|是| F[资源估算]
    F --> G{内存足够?}
    G -->|否| H[触发内存回收<br/>或拒绝执行]
    G -->|是| I[执行 execute/preview]
    I --> J[进度报告]
    J --> K[完成]
    K --> L[缓存输出到 Context]
    L --> M[触发脏追踪传播]
```

## 开发自定义算子（imgcore-ops-sdk）

SDK 为插件算子开发者提供以下工具：

### Operator 宏

```rust
#[derive(Operator)]
#[operator(
    id = "myplugin:custom_blur",
    name = "自定义模糊",
    category = "Filter",
    version = "1.0.0"
)]
pub struct CustomBlur {
    #[parameter(widget = "slider", label = "模糊半径", range = (0.5, 50.0), default = 5.0)]
    pub radius: f64,

    #[parameter(widget = "select", label = "模糊类型", options = ["gaussian", "box", "median"])]
    pub blur_type: String,
}

#[async_trait]
impl Operator for CustomBlur {
    async fn execute(&self, ctx: &ExecutionContext) -> Result<OperatorOutput, OperatorError> {
        let input = ctx.inputs.get(&0).unwrap().as_image()?;
        let radius = self.radius;

        let output = match self.blur_type.as_str() {
            "gaussian" => gaussian_blur(input, radius),
            "box" => box_blur(input, radius),
            "median" => median_blur(input, radius as u32),
            _ => return Err(OperatorError::InvalidParam("blur_type".into())),
        };

        let metrics = ExecutionMetrics {
            duration: Duration::from_millis(0),
            peak_memory: output.len(),
            pixel_ops: (output.width() * output.height()) as u64,
            gpu_used: false,
        };

        Ok(OperatorOutput::single(output, metrics))
    }

    async fn preview(&self, ctx: &ExecutionContext) -> Result<OperatorOutput, OperatorError> {
        // 自动降采样
        let input = ctx.downsample_input()?;
        self.execute_preview_on_small(input).await
    }
}
```

### Helper 工具

SDK 提供了常用的图像处理辅助函数：

```rust
// 像素级操作的辅助函数
pub fn apply_per_pixel<F>(src: &ImageBuffer, mut f: F) -> ImageBuffer
where
    F: FnMut(f32, f32, f32, f32) -> (f32, f32, f32, f32);

// 色域转换辅助
pub fn convert_color(src: &ImageBuffer, from: ColorSpace, to: ColorSpace) -> ImageBuffer;

// LUT 应用
pub fn apply_lut(src: &ImageBuffer, lut: &Lut3D) -> ImageBuffer;

// 蒙版合成
pub fn apply_mask(src: &ImageBuffer, mask: &ImageBuffer) -> ImageBuffer;
```

### 资源管理

SDK 提供资源估算的缺省实现，插件可以覆盖：

```rust
impl ResourceEstimator for CustomBlur {
    fn estimate(&self, input: &ResourceInput) -> ResourceRequirement {
        ResourceRequirement {
            min_memory: input.total_pixels as usize * 4 * 4, // f32 x 4 通道
            preferred_memory: input.total_pixels as usize * 4 * 4 * 2, // 临时缓冲区
            compute_intensity: ComputeIntensity::Medium,
            gpu_friendly: false,
        }
    }
}
```

## 缓存与去重

算子系统内置了结果缓存：

```rust
pub struct OpCache {
    cache: LruCache<CacheKey, Arc<OperatorOutput>>,
}

impl OpCache {
    /// 检查缓存中是否有相同参数 + 相同输入的记录
    pub fn get(&self, params: &HashMap<String, Value>, input_ids: &[NodeId]) -> Option<Arc<OperatorOutput>>;
    pub fn set(&mut self, params: &HashMap<String, Value>, input_ids: &[NodeId], output: Arc<OperatorOutput>);
}
```

缓存的 key 基于参数哈希 + 输入节点 ID + 输入节点版本号（修改次数）。同一组参数和输入在短时间内重复请求时直接返回缓存结果。

## 与 DAG 引擎的协作

算子执行前需要从 DAG 的执行上下文中收集输入，执行后需要将输出写回上下文：

```mermaid
flowchart LR
    subgraph "执行流程"
        EX[imgcore-dag Executor]
        REG[OpRegistry]
        OP[Operator]
    end

    EX -->|1. 按算子 ID 获取| REG
    REG -->|2. 创建或复用实例| OP
    EX -->|3. 收集输入数据| OP
    EX -->|4. 传递参数| OP
    OP -->|5. execute()| EX
    EX -->|6. 缓存输出| EX
```

`OpRegistry` 是全局算子注册表：

```rust
pub struct OpRegistry {
    operators: HashMap<OperatorId, Box<dyn OperatorFactory>>,
    plugin_operators: Vec<OperatorId>,
}

impl OpRegistry {
    /// 注册内置算子
    pub fn register_builtin<O: Operator + 'static>(&mut self, factory: fn() -> O);

    /// 注册插件算子
    pub fn register_plugin(&mut self, id: OperatorId, factory: Box<dyn OperatorFactory>);

    /// 创建算子实例
    pub fn create(&self, id: &OperatorId) -> Result<Box<dyn Operator>, RegistryError>;
}
```

## 代码规模估算

### imgcore-ops-sdk

| 组件 | 预计行数 |
|------|----------|
| Operator trait 定义 | ~150 |
| ExecutionContext 定义 | ~100 |
| PortDefinition / PortData | ~100 |
| OperatorOutput / ExecutionMetrics | ~80 |
| Operator 宏 | ~150 |
| 辅助函数（per_pixel, LUT, mask） | ~400 |
| ResourceEstimator | ~100 |
| OpCache | ~200 |
| **小计** | **~1,280** |

### imgcore-ops-builtin

| 算子类别 | 预计行数 |
|----------|----------|
| 基础调整（6 个算子） | ~600 |
| 色调调整（4 个算子） | ~500 |
| 色彩调整（5 个算子） | ~700 |
| 细节调整（4 个算子） | ~600 |
| 几何变换（5 个算子） | ~500 |
| 滤镜与效果（4 个算子） | ~450 |
| 注册入口 | ~200 |
| 测试 | ~800 |
| **小计** | **~4,350** |

**两包合计：~5,630 行**

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 基础调整全管线（曝光+对比度+白平衡，10MP） | < 50 ms |
| 曲线调整（30 个控制点，10MP） | < 100 ms |
| HSL 调整（全部 8 通道，10MP） | < 150 ms |
| 锐化（10MP，amount=100, radius=1） | < 200 ms |
| 降噪（10MP，高降噪） | < 500 ms |
| 透视校正（10MP） | < 300 ms |
| 算子实例化（首次） | < 1 ms |
| OpCache 命中（缓存有效） | < 0.1 ms |
