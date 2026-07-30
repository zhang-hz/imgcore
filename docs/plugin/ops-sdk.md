# 算子 SDK

## 概述

`imgcore-ops-sdk` 是 imgcore 插件系统的核心 SDK crate，定义了所有图像处理算子必须实现的 trait、上下文对象、端口元数据和错误类型。无论内置算子还是第三方插件算子，都遵从同一套契约。

SDK 的设计原则：

| 原则 | 说明 |
|------|------|
| **trait 驱动** | 所有行为通过 trait 表达，不依赖虚表继承 |
| **纯函数语义** | 相同输入 + 相同参数 → 相同输出，无副作用 |
| **类型安全** | 参数类型由 JSON Schema 定义，运行时校验 |
| **线程安全** | 所有 trait 要求 `Send + Sync`，可在 rayon 线程池中并行执行 |
| **最小依赖** | 只依赖 `imgcore-buffer`、`serde`、`serde_json`、`thiserror` |

---

## 核心 Trait：`ImageOp`

`ImageOp` 是所有算子的根 trait。输入算子、输出算子和滤镜算子都实现它。

```rust
// imgcore-ops-sdk/src/image_op.rs
pub trait ImageOp: Send + Sync {
    /// 算子唯一标识符（如 "image.exposure"）
    fn id(&self) -> &str;

    /// JSON Schema 引用（定义参数结构）
    fn schema(&self) -> &Value;

    /// 当前参数值
    fn params(&self) -> &Value;

    /// 设置参数，校验失败返回 SchemaError
    fn set_params(&mut self, params: Value) -> Result<(), SchemaError>;

    /// 输入端口元数据
    fn inputs_meta(&self) -> &[PortMeta] { &[] }

    /// 输出端口元数据
    fn outputs_meta(&self) -> &[PortMeta] { &[] }

    /// 核心处理函数
    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError>;

    /// 是否需要文件 I/O（输入/输出节点返回 true）
    fn needs_io(&self) -> bool { false }
}
```

### 五元组契约

每个 trait 方法遵循固定的五元组描述格式：

#### `fn id() -> &str`

| 维度 | 内容 |
|------|------|
| 职责 | 返回算子在注册表中的唯一标识 |
| 输入 | `&self` |
| 输出 | `&str` —— 点分命名空间格式的字符串 |
| 不变量 | 返回值在算子整个生命周期中不变；不同实例必须返回相同值 |
| 错误 | 从不失败 |

#### `fn schema() -> &Value`

| 维度 | 内容 |
|------|------|
| 职责 | 返回 JSON Schema 引用，定义该算子的参数结构 |
| 输入 | `&self` |
| 输出 | `&serde_json::Value` —— JSON Schema draft-07 |
| 不变量 | 返回值在算子生命周期中不变；同一个类的所有实例共享同一份 schema |
| 错误 | 从不失败 |

#### `fn params() -> &Value`

| 维度 | 内容 |
|------|------|
| 职责 | 返回当前参数值（JSON 对象） |
| 输入 | `&self` |
| 输出 | `&serde_json::Value` —— 当前参数快照 |
| 不变量 | 参数值必须符合 `schema()` 定义的约束 |
| 错误 | 从不失败 |

#### `fn set_params(params) -> Result<(), SchemaError>`

| 维度 | 内容 |
|------|------|
| 职责 | 更新算子参数，对新值执行 Schema 校验 |
| 输入 | `params: Value` —— 完整的参数 JSON 对象 |
| 输出 | `Ok(())` 或 `Err(SchemaError)` |
| 不变量 | 调用后 `params()` 返回更新后的值；校验失败时参数不变 |
| 错误 | `SchemaError::ValidationError` —— 值不符合 schema；`MissingField` —— 缺少必需字段 |

#### `fn process(ctx, inputs) -> Result<Vec<SharedImage>, OpError>`

| 维度 | 内容 |
|------|------|
| 职责 | 对输入图像应用算子逻辑，产生输出图像 |
| 输入 | `ctx: &mut OpContext` —— 执行上下文（线程池、ROI、取消令牌）；`inputs: &[SharedImage]` —— 上游输入 |
| 输出 | `Vec<SharedImage>` —— 输出的图像列表（长度对应 `outputs_meta()`） |
| 不变量 | 输入图像不可变；输出图像是新建的 `SharedImage`；同一组输入产生比特级相同的输出 |
| 错误 | `OpError::InvalidInput` —— 输入不满足要求；`OpError::InvalidParam` —— 参数无效；`OpError::InternalError` —— 处理过程中发生内部错误 |

---

## 参数管理

参数通过 JSON Schema 定义，通过 `set_params` / `params` 方法访问。

### 参数声明模式

```rust
// 在 Exposure 算子中
impl Exposure {
    pub fn new() -> Self {
        Self {
            id: "image.exposure".into(),
            schema: serde_json::json!({
                "$schema": "http://json-schema.org/draft-07/schema#",
                "title": "Exposure",
                "type": "object",
                "properties": {
                    "ev": {
                        "type": "number",
                        "minimum": -10.0,
                        "maximum": 10.0,
                        "default": 0.0,
                        "description": "曝光补偿值（EV）"
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["global", "highlight", "shadow"],
                        "default": "global",
                        "description": "曝光调整模式"
                    }
                },
                "required": ["ev"]
            }),
            params: serde_json::json!({"ev": 0.0, "mode": "global"}),
        }
    }
}

impl ImageOp for Exposure {
    fn schema(&self) -> &Value { &self.schema }
    fn params(&self) -> &Value { &self.params }

    fn set_params(&mut self, params: Value) -> Result<(), SchemaError> {
        // 使用 jsonschema crate 校验
        validate(&self.schema, &params)
            .map_err(|e| SchemaError::ValidationError(e.to_string()))?;
        self.params = params;
        Ok(())
    }

    // ...
}
```

### 参数校验

```mermaid
flowchart LR
    A[前端 UI 调整] --> B[serialize 为 JSON]
    B --> C[通过 Tauri invoke 传参]
    C --> D[set_params 调用]
    D --> E{jsonschema 校验}
    E -->|通过| F[更新内部状态]
    E -->|拒绝| G[返回 SchemaError]
    G --> H[前端显示校验错误]
    F --> I[触发 DAG 重算]
```

---

## 端口系统

算子通过端口（`PortMeta`）声明其输入/输出类型信息。DAG 引擎使用端口信息验证连接的有效性。

```rust
// imgcore-ops-sdk/src/port.rs
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PortMeta {
    /// 端口名称，如 "input"
    pub name: String,
    /// 通道数（1 = 灰度, 3 = RGB, 4 = RGBA）
    pub channels: u8,
    /// 期望的色彩空间
    pub color_space: ColorSpaceTag,
    /// 是否可选
    pub optional: bool,
}
```

### 端口声明示例

```rust
// 一个接受 RGBA 输入、输出 RGBA 的算子
impl ImageOp for MyFilter {
    fn inputs_meta(&self) -> &[PortMeta] {
        &[PortMeta::new("input", 4, ColorSpaceTag::LinearRgb)]
    }

    fn outputs_meta(&self) -> &[PortMeta] {
        &[PortMeta::new("output", 4, ColorSpaceTag::LinearRgb)]
    }
}
```

### 端口兼容性

DAG 引擎在连接两个算子时检查端口兼容性：

```rust
impl PortMeta {
    pub fn is_compatible_with(&self, source: &PortMeta) -> bool {
        // 简化判断：通道数一致即可连接
        // 色彩空间转换由负责的算子处理
        self.channels == source.channels
    }
}
```

当前实现只检查通道数一致。色彩空间的差异由连接链中的 `ColorSpace` 算子显式处理。

---

## 上下文对象：`OpContext`

`OpContext` 提供算子执行时的上下文环境。

```rust
// imgcore-ops-sdk/src/context.rs
#[derive(Clone)]
pub struct OpContext {
    /// 线程池引用——算子可使用它进行内部并行
    pub thread_pool: Arc<rayon::ThreadPool>,
    /// 感兴趣区域（ROI）——只处理该区域，None 表示全图
    pub roi: Option<Rect>,
    /// 取消令牌——检查是否被取消
    pub cancel: CancelToken,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
```

### 取消令牌

`CancelToken` 是一种轻量的取消机制，基于 `AtomicBool` 实现：

```rust
#[derive(Clone)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Acquire)
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
    }
}
```

算子应定期检查取消状态。推荐检查频率：每处理 64 行像素或每处理一个 256×256 图块时检查一次。

```rust
fn process(&self, ctx: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
    let img = &inputs[0];
    let mut out = (*img).clone();

    for y in 0..img.height() {
        // 每 64 行检查一次取消
        if y % 64 == 0 && ctx.cancel.is_cancelled() {
            return Err(OpError::InternalError("cancelled".into()));
        }

        for x in 0..img.width() {
            // ... 像素处理
        }
    }

    Ok(vec![Arc::new(out)])
}
```

### 进度报告

算子可以通过 `OpContext` 中的进度回调报告处理进度：

```rust
pub type ProgressFn = Box<dyn Fn(f32) + Send + Sync>;

// 用法（需要算子在 OpContext 中设置进度回调）
if let Some(ref progress) = ctx.progress {
    progress(current_row as f32 / total_rows as f32);
}
```

---

## 错误类型

SDK 定义了两类错误：

### 算子错误：`OpError`

```rust
#[derive(Debug, Error, PartialEq, Clone)]
pub enum OpError {
    /// 输入不满足要求（如缺少输入、数据损坏）
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// 参数无效
    #[error("invalid parameter: {0}")]
    InvalidParam(String),

    /// I/O 错误
    #[error("I/O error: {0}")]
    IoError(String),

    /// 内部错误（如算法异常）
    #[error("internal error: {0}")]
    InternalError(String),

    /// 插件返回的错误码
    #[error("plugin error code: {0}")]
    PluginError(i32),

    /// 操作未实现（占位算子使用）
    #[error("process not implemented")]
    NotImplemented,
}
```

### Schema 错误：`SchemaError`

```rust
#[derive(Debug, Error, PartialEq, Clone)]
pub enum SchemaError {
    /// JSON 格式错误
    #[error("invalid JSON: {0}")]
    InvalidJson(String),

    /// 类型不匹配
    #[error("type mismatch: expected {expected}, got {actual}")]
    TypeMismatch { expected: String, actual: String },

    /// 校验失败
    #[error("validation error: {0}")]
    ValidationError(String),

    /// 缺少必需字段
    #[error("required field missing: {0}")]
    MissingField(String),
}
```

### 错误处理最佳实践

```rust
fn process(&self, ctx: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
    // 1. 前置校验
    if inputs.is_empty() {
        return Err(OpError::InvalidInput("需要一个输入图像".into()));
    }
    if inputs[0].channels() < 3 {
        return Err(OpError::InvalidInput("需要至少 3 通道图像".into()));
    }

    // 2. 参数校验
    let ev = self.params.get("ev")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| OpError::InvalidParam("缺少 ev 参数".into()))?;

    // 3. 算法逻辑（使用 ? 传播错误）
    let result = apply_exposure(&inputs[0], ev as f32)
        .map_err(|e| OpError::InternalError(e.to_string()))?;

    Ok(vec![Arc::new(result)])
}
```

---

## 辅助 Trait：`InputOp` 和 `OutputOp`

除了核心的 `ImageOp`，SDK 还提供了两个标记 Trait。

### `InputOp`

```rust
pub trait InputOp: ImageOp {
    /// 源文件路径（从文件读取时返回 Some）
    fn source_path(&self) -> Option<&PathBuf> { None }
}
```

输入算子产生图像的来源。内置的 `MemoryInput` 是最简单的实现：

```rust
pub struct MemoryInput {
    id: String,
    image: SharedImage,
}

impl ImageOp for MemoryInput {
    fn id(&self) -> &str { &self.id }
    fn process(&self, _ctx: &mut OpContext, _inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        Ok(vec![SharedImage::clone(&self.image)])
    }
    // ... schema / params 返回空 JSON
}
```

### `OutputOp`

```rust
pub trait OutputOp: ImageOp {
    /// 目标路径
    fn destination_path(&self) -> Option<&Path> { None }
    /// 上次写入是否成功
    fn last_written_ok(&self) -> bool { true }
}
```

输出算子是 DAG 的终端节点。内置的 `MemoryOutput` 将结果保存在内存中供测试用：

```rust
pub struct MemoryOutput {
    id: String,
    last: Mutex<Option<SharedImage>>,
}

impl ImageOp for MemoryOutput {
    fn process(&self, _ctx: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        let img = inputs.first()
            .ok_or_else(|| OpError::InvalidInput("output 需要上游 input".into()))?
            .clone();
        *self.last.lock().unwrap() = Some(SharedImage::clone(&img));
        Ok(vec![img])
    }
}

impl MemoryOutput {
    pub fn last(&self) -> Option<SharedImage> {
        self.last.lock().unwrap().clone()
    }
}
```

---

## 算子注册表：`OpRegistry`

`OpRegistry` 管理所有可用算子的注册和查询。

```rust
pub struct OpRegistry {
    by_id: BTreeMap<String, (BoxedImageOp, OpDescriptor)>,
}

impl OpRegistry {
    pub fn new() -> Self;

    /// 注册一个算子
    pub fn register(&mut self, op: BoxedImageOp, desc: OpDescriptor);

    /// 通过 ID 获取算子实例
    pub fn get(&self, id: &str) -> Option<&BoxedImageOp>;

    /// 列出所有注册的算子描述符
    pub fn list(&self) -> Vec<OpDescriptor>;

    /// 按分类列出算子
    pub fn list_by_category(&self, category: OpCategory) -> Vec<OpDescriptor>;
}

#[derive(Clone, Debug)]
pub struct OpDescriptor {
    pub id: String,
    pub display_name: String,
    pub category: OpCategory,
    pub schema_json: serde_json::Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCategory {
    Input,
    Output,
    Filter,      // 滤镜类
    Transform,   // 几何变换
    Color,       // 色彩调整
    Metadata,    // 元数据操作
}
```

### 注册表工作流

```mermaid
flowchart TB
    subgraph Init [初始化]
        A[内置算子工厂] --> B[创建算子实例]
        B --> C[创建 OpDescriptor]
        C --> D[调用 OpRegistry::register]
    end

    subgraph Plugin [插件加载]
        E[dlopen 插件] --> F[调用 register_nodes]
        F --> G[插件创建算子描述符]
        G --> D
    end

    subgraph Usage [运行时]
        D --> H[OpRegistry 存储]
        H --> I[前端查询 list]
        H --> J[DAG 引擎 get 实例]
        J --> K[克隆算子用于 DAG 节点]
    end
```

---

## BufferAccess：像素缓冲区访问

虽然 `BufferAccess` 并非 `imgcore-ops-sdk` 中定义的独立 trait，但 SDK 通过 `ImageF32` 上的方法提供了统一的像素访问接口。所有算子通过这些方法读写像素数据。

### 像素访问方法

```rust
impl ImageF32 {
    /// 获取整个像素缓冲区（只读）
    pub fn as_slice(&self) -> &[f32];

    /// 获取整个像素缓冲区（可变）
    pub fn as_slice_mut(&mut self) -> &mut [f32];

    /// 获取指定像素（只读）
    pub fn pixel(&self, x: u32, y: u32) -> &[f32];

    /// 获取指定像素（可变）
    pub fn pixel_mut(&mut self, x: u32, y: u32) -> &mut [f32];
}
```

### 高效像素处理模式

对于性能密集型的算子，推荐使用行扫描模式：

```rust
// 推荐：按行处理 + 可变借用
fn process_row_by_row(img: &ImageF32) -> ImageF32 {
    let mut out = (*img).clone();
    let ch = img.channels() as usize;
    let stride = img.stride_pixels() as usize;

    for y in 0..img.height() {
        let row_start = (y * stride) as usize;
        let row = out.as_slice_mut();

        for x in 0..img.width() as usize {
            let idx = row_start + x * ch;
            // 对 row[idx..idx+ch] 进行操作
            row[idx] *= 1.2;        // R
            row[idx + 1] *= 1.2;    // G
            row[idx + 2] *= 1.2;    // B
            // row[idx + 3] 是 Alpha 通道，不变
        }
    }

    out
}
```

### Arc 写时克隆

`SharedImage` 是 `Arc<ImageF32>` 的类型别名。当多个 DAG 节点共享同一图像时，写时克隆避免了不必要的复制：

```rust
pub type SharedImage = Arc<ImageF32>;

/// 写时克隆：如果 Arc 强引用计数为 1，复用底层缓冲区
pub fn cow_clone_for_write(this: &SharedImage) -> SharedImage {
    if Arc::strong_count(this) == 1 {
        Arc::clone(this)  // 零成本复用
    } else {
        // 深拷贝
        let mut copy = ImageF32::new(
            this.width(), this.height(),
            this.channels(), this.color_space(),
        ).unwrap();
        copy.as_slice_mut().copy_from_slice(this.as_slice());
        Arc::new(copy)
    }
}
```

### 缓冲区布局

```mermaid
flowchart TB
    subgraph Layout [像素缓冲区布局]
        A[ImageF32] --> B[width: u32]
        A --> C[height: u32]
        A --> D[stride_pixels: u32]
        A --> E[channels: u8]
        A --> F[pixels: AlignedVec<f32>]
    end

    subgraph Memory [内存布局]
        G["行 0: R G B A R G B A ... (stride_pixels 个像素)"]
        H["行 1: R G B A R G B A ..."]
        I["行 2: R G B A R G B A ..."]
        J["... (height 行)"]
    end

    F --> Memory

    subgraph Align [对齐要求]
        K["第一行起始地址 64 字节对齐"]
        L["stride_bytes = ceil(width * ch * 4 / 64) * 64"]
    end

    Memory --> Align
```

关键内存属性：

| 属性 | 约束 | 原因 |
|------|------|------|
| 行起始对齐 | 64 字节 | SIMD 向量加载要求 |
| 像素格式 | Interleaved RGBA F32 | 每像素 16 字节 |
| 通道数 | 1, 3, 或 4 | 灰度 / RGB / RGBA |
| Stride 对齐 | 64 的倍数 | 每行起始对齐 |

---

## 实现一个完整算子

以下是一个完整的算子实现模板，展示了 SDK 所有关键接口的使用：

```rust
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_ops_sdk::{
    ImageOp, OpContext, OpError, PortMeta, SchemaError,
};
use serde_json::{json, Value};
use std::sync::Arc;

/// 一个简单的亮度和对比度调整算子
pub struct BrightnessContrast {
    id: String,
    schema: Value,
    params: Value,
}

impl BrightnessContrast {
    pub fn new() -> Self {
        Self {
            id: "image.brightness_contrast".into(),
            schema: json!({
                "$schema": "http://json-schema.org/draft-07/schema#",
                "type": "object",
                "properties": {
                    "brightness": {
                        "type": "number",
                        "minimum": -1.0,
                        "maximum": 1.0,
                        "default": 0.0,
                        "description": "亮度调整"
                    },
                    "contrast": {
                        "type": "number",
                        "minimum": -1.0,
                        "maximum": 1.0,
                        "default": 0.0,
                        "description": "对比度调整"
                    }
                },
                "required": []
            }),
            params: json!({"brightness": 0.0, "contrast": 0.0}),
        }
    }
}

impl ImageOp for BrightnessContrast {
    fn id(&self) -> &str { &self.id }
    fn schema(&self) -> &Value { &self.schema }
    fn params(&self) -> &Value { &self.params }

    fn set_params(&mut self, params: Value) -> Result<(), SchemaError> {
        // 校验参数
        imgcore_ops_sdk::validate(&self.schema, &params)
            .map_err(|e| SchemaError::ValidationError(e.to_string()))?;
        self.params = params;
        Ok(())
    }

    fn inputs_meta(&self) -> &[PortMeta] {
        &[PortMeta::new("input", 4, ColorSpaceTag::LinearRgb)]
    }

    fn outputs_meta(&self) -> &[PortMeta] {
        &[PortMeta::new("output", 4, ColorSpaceTag::LinearRgb)]
    }

    fn process(&self, ctx: &mut OpContext, inputs: &[SharedImage]) -> Result<Vec<SharedImage>, OpError> {
        let input = inputs.first()
            .ok_or_else(|| OpError::InvalidInput("需要一个输入图像".into()))?;

        let brightness = self.params["brightness"].as_f64().unwrap_or(0.0) as f32;
        let contrast = self.params["contrast"].as_f64().unwrap_or(0.0) as f32;

        // 应用写时克隆
        let mut out = (*input).clone();
        let ch = input.channels() as usize;
        let stride = input.stride_pixels() as usize;
        let height = input.height();
        let width = input.width() as usize;

        let contrast_factor = (1.0 + contrast) / (1.0 - contrast + 1e-6);

        for y in 0..height {
            // 取消检查
            if y % 64 == 0 && ctx.cancel.is_cancelled() {
                return Err(OpError::InternalError("cancelled".into()));
            }

            let row_slice = out.as_slice_mut();
            let row_start = y as usize * stride;

            for x in 0..width {
                let idx = row_start + x * ch;
                // 亮度调整
                row_slice[idx]     = (row_slice[idx] + brightness).clamp(0.0, 1.0);
                row_slice[idx + 1] = (row_slice[idx + 1] + brightness).clamp(0.0, 1.0);
                row_slice[idx + 2] = (row_slice[idx + 2] + brightness).clamp(0.0, 1.0);
                // 对比度调整
                row_slice[idx]     = ((row_slice[idx] - 0.5) * contrast_factor + 0.5).clamp(0.0, 1.0);
                row_slice[idx + 1] = ((row_slice[idx + 1] - 0.5) * contrast_factor + 0.5).clamp(0.0, 1.0);
                row_slice[idx + 2] = ((row_slice[idx + 2] - 0.5) * contrast_factor + 0.5).clamp(0.0, 1.0);
            }
        }

        Ok(vec![Arc::new(out)])
    }
}
```

---

## 测试算子

SDK 提供了 `MemoryInput` 和 `MemoryOutput` 用于编写测试：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_buffer::{ColorSpaceTag, ImageF32};
    use imgcore_ops_sdk::{MemoryInput, OpContext};
    use std::sync::Arc;

    fn make_test_image() -> SharedImage {
        let mut img = ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap();
        for y in 0..4 {
            for x in 0..4 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
            }
        }
        Arc::new(img)
    }

    #[test]
    fn test_brightness_increases_values() {
        let input = make_test_image();
        let mut op = BrightnessContrast::new();
        op.set_params(json!({"brightness": 0.2, "contrast": 0.0})).unwrap();

        let mut ctx = OpContext::new();
        let outputs = op.process(&mut ctx, &[input]).unwrap();
        let result = &outputs[0];

        let pixel = result.pixel(0, 0);
        assert!((pixel[0] - 0.7).abs() < 1e-5, "亮度应增加 0.2");
        assert_eq!(pixel[3], 1.0, "Alpha 不变");
    }

    #[test]
    fn test_missing_input_returns_error() {
        let op = BrightnessContrast::new();
        let mut ctx = OpContext::new();
        let result = op.process(&mut ctx, &[]);
        assert!(matches!(result, Err(OpError::InvalidInput(_))));
    }
}
```

---

## SDK 依赖关系

```mermaid
flowchart LR
    A[imgcore-ops-sdk] --> B[imgcore-buffer]
    A --> C[serde]
    A --> D[serde_json]
    A --> E[thiserror]
    A --> F[tracing]

    B --> G[aligned-vec]

    subgraph Test [测试依赖]
        A --> H[imgcore-test-utils]
    end
```

SDK 设计保持最小依赖，确保插件开发者只需链接少量 crate 即可实现算子。

---

## 最佳实践总结

| 实践 | 说明 |
|------|------|
| **使用 `&self` 而非 `&mut self`** | `process` 取得 `&self`，算子在处理时不可变——所有可变状态通过输出图像表达 |
| **校验参数在 `set_params` 中** | 不要等到 `process` 才检查参数 |
| **报告有意义的错误** | 错误信息应当说明什么出了问题以及为什么 |
| **利用写时克隆** | 只在需要修改时克隆，减少不必要的内存分配 |
| **支持取消** | 周期性地检查 `ctx.cancel.is_cancelled()` |
| **使用 `as_slice_mut` 批量访问** | 逐像素 `pixel_mut` 开销大；推荐行内直接操作切片 |
| **声明端口** | 即使算子只有一个输入/输出，也要正确声明 `inputs_meta` / `outputs_meta` |
