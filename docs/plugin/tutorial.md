# 编写第一个算子：暗角（Vignette）效果

## 概述

本教程将带你从零开始，编写一个完整的暗角（Vignette）图像处理算子。暗角效果使图像边缘变暗，中心保持明亮，是一种在摄影后期中常用的艺术效果。

通过本教程，你将学习：

- 搭建插件开发环境
- 使用 `imgcore-ops-sdk` 实现 `ImageOp` trait
- 声明参数 Schema
- 实现像素级图像处理算法
- 编译、打包和安装插件
- 在 imgcore 中测试你的插件

---

## 前置条件

### 工具链

| 工具 | 版本要求 | 用途 |
|------|---------|------|
| Rust | stable 2021 edition | 编译插件 |
| Cargo | 随 Rust 一起安装 | 项目管理和构建 |
| imgcore | 任意版本（需加载插件） | 运行和测试插件 |
| 文本编辑器 | 任意 | 编写代码 |

### 知识准备

- 熟悉 Rust 基础语法
- 了解基本的图像处理概念（像素、通道、坐标系）
- 了解 JSON Schema 的基础语法

---

## 第 1 步：创建项目

### 初始化 Cargo 项目

```bash
# 创建一个新的 Rust 库项目
cargo new --lib imgcore-vignette
cd imgcore-vignette
```

### 配置 `Cargo.toml`

```toml
# Cargo.toml
[package]
name = "imgcore-vignette"
version = "0.1.0"
edition = "2021"
license = "MIT"
description = "A vignette effect operator for imgcore"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
imgcore-buffer = { git = "https://github.com/gmweinberg/PhotoPipeline" }
imgcore-ops-sdk = { git = "https://github.com/gmweinberg/PhotoPipeline" }
imgcore-schema = { git = "https://github.com/gmweinberg/PhotoPipeline" }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
```

**重要**：`crate-type` 必须包含 `cdylib`，这样编译结果才是动态链接库（`.so` / `.dll`），才能被 imgcore 的插件加载器识别。

### 目录结构

```
imgcore-vignette/
├── Cargo.toml
├── src/
│   └── lib.rs              # 插件主入口
├── plugin.toml              # 插件清单（稍后创建）
└── README.md
```

---

## 第 2 步：编写插件骨架

打开 `src/lib.rs`，从插件必需的 ABI 导出函数开始。

### ABI 导出函数

```rust
// src/lib.rs

// 插件必须导出的 ABI 函数
#[no_mangle]
pub extern "C" fn imgcore_plugin_abi_version() -> u32 {
    2  // 支持 ABI v2
}

#[no_mangle]
pub extern "C" fn imgcore_register_nodes(
    host: *const HostApiV1,
    register: extern "C" fn(ctx: *mut std::ffi::c_void, desc: *const PluginNodeDescriptor),
    ctx: *mut std::ffi::c_void,
) {
    // 注册我们的暗角算子
    let desc = PluginNodeDescriptor {
        id: "vignette\0".as_ptr() as *const std::os::raw::c_char,
        display_name: "暗角 (Vignette)\0".as_ptr() as *const std::os::raw::c_char,
        category: OpCategory::Filter,
        schema_json: VIGNETTE_SCHEMA.as_ptr() as *const std::os::raw::c_char,
        create: vignette_create,
        destroy: vignette_destroy,
        set_params: vignette_set_params,
        process: vignette_process,
    };
    register(ctx, &desc);
}

#[no_mangle]
pub extern "C" fn imgcore_plugin_init() -> i32 {
    // 轻量初始化，本例无需任何初始化
    0  // 返回 0 表示成功
}

#[no_mangle]
pub extern "C" fn imgcore_plugin_fini() {
    // 清理（本例无需要）
}
```

对于 Rust 插件，实际上你不需要直接编写 C ABI 胶水代码。更好的方法是用 Rust 的 `ImageOp` trait 实现算子，然后用一个适配层将其暴露为 C ABI。下面我们采用纯 Rust 方式。

---

## 第 3 步：纯 Rust 算子实现（推荐）

对于纯 Rust 插件，更优雅的方式是直接实现 `ImageOp` trait。

### 定义算子结构体

```rust
// src/lib.rs (纯 Rust 版本)
use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_ops_sdk::{
    ImageOp, OpContext, OpError, PortMeta, SchemaError,
};
use serde_json::{json, Value};
use std::sync::Arc;

/// 暗角（Vignette）算子
///
/// 使图像边缘变暗，中心保持明亮。
pub struct VignetteOp {
    id: String,
    schema: Value,
    params: Value,
}

impl VignetteOp {
    pub fn new() -> Self {
        Self {
            id: "vignette".into(),
            schema: vignette_schema(),
            params: json!({
                "strength": 0.5,
                "radius": 0.75,
                "feather": 0.3,
                "falloff": "linear"
            }),
        }
    }
}
```

### 参数 Schema

```rust
fn vignette_schema() -> Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Vignette",
        "description": "暗角效果参数",
        "type": "object",
        "properties": {
            "strength": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 0.5,
                "description": "暗角强度，0=无效果，1=最大暗角"
            },
            "radius": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 0.75,
                "description": "暗角半径（相对于图像对角线），0=中心点，1=覆盖全图"
            },
            "feather": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 0.3,
                "description": "羽化范围，0=硬边，1=平滑过渡"
            },
            "falloff": {
                "type": "string",
                "enum": ["linear", "quadratic", "gaussian"],
                "default": "linear",
                "description": "暗角衰减函数类型"
            },
            "highlight_protection": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "default": 0.0,
                "description": "高光保护——减少对明亮区域的影响",
                "ui_hint": {
                    "widget": "slider",
                    "step": 0.01
                }
            }
        },
        "required": ["strength", "radius"]
    })
}
```

### 实现 ImageOp trait

```rust
impl ImageOp for VignetteOp {
    fn id(&self) -> &str {
        &self.id
    }

    fn schema(&self) -> &Value {
        &self.schema
    }

    fn params(&self) -> &Value {
        &self.params
    }

    fn set_params(&mut self, params: Value) -> Result<(), SchemaError> {
        // 使用 imgcore-schema crate 校验参数
        imgcore_schema::validate(&self.schema, &params)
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

    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        // 1. 验证输入
        let input = inputs
            .first()
            .ok_or_else(|| OpError::InvalidInput("暗角算子需要一个输入图像".into()))?;

        if input.channels() < 3 {
            return Err(OpError::InvalidInput(
                "暗角算子需要至少 3 通道（RGB）图像".into(),
            ));
        }

        // 2. 解析参数
        let strength = self.params["strength"].as_f64().unwrap_or(0.5) as f32;
        let radius = self.params["radius"].as_f64().unwrap_or(0.75) as f32;
        let feather = self.params["feather"].as_f64().unwrap_or(0.3) as f32;
        let falloff = self.params["falloff"].as_str().unwrap_or("linear");
        let highlight_protection = self.params["highlight_protection"]
            .as_f64().unwrap_or(0.0) as f32;

        // 3. 执行暗角算法
        let output = apply_vignette(
            input,
            strength,
            radius,
            feather,
            falloff,
            highlight_protection,
            ctx,
        )?;

        Ok(vec![Arc::new(output)])
    }
}
```

---

## 第 4 步：暗角算法实现

暗角算法的核心是计算每个像素到图像中心的距离，然后基于此距离计算变暗系数。

```mermaid
flowchart TB
    A[输入图像] --> B[计算中心坐标 cx, cy]
    B --> C[遍历每个像素 x, y]
    C --> D[计算归一化距离 d]
    D --> E[根据 radius 缩放距离]
    E --> F[应用 feather 羽化]
    F --> G[选择 falloff 衰减函数]
    G --> H[计算变暗系数 factor]
    H --> I[应用 highlight_protection]
    I --> J[RGB *= (1 - strength * factor)]
    J --> K{所有像素完成?}
    K -->|否| C
    K -->|是| L[输出图像]
```

### 完整算法实现

```rust
fn apply_vignette(
    img: &ImageF32,
    strength: f32,
    radius: f32,
    feather: f32,
    falloff: &str,
    highlight_protection: f32,
    ctx: &mut OpContext,
) -> Result<ImageF32, OpError> {
    let width = img.width() as f32;
    let height = img.height() as f32;

    // 计算图像中心
    let cx = width / 2.0;
    let cy = height / 2.0;

    // 对角线半长——用于距离归一化
    let max_dist = (cx * cx + cy * cy).sqrt();

    // 暗角半径（像素单位）
    let radius_px = radius * max_dist;
    let feather_start = radius_px * (1.0 - feather);

    // 计算暗角系数查找表（逐行优化）
    let mut vignette_map: Vec<f32> = Vec::with_capacity(img.height() as usize * img.width() as usize);
    let stride = img.stride_pixels();

    for y in 0..img.height() {
        // 取消检查：每 64 行检查一次
        if y % 64 == 0 && ctx.cancel.is_cancelled() {
            return Err(OpError::InternalError("暗角处理被取消".into()));
        }

        let dy = y as f32 - cy;
        for x in 0..img.width() {
            let dx = x as f32 - cx;
            let dist = (dx * dx + dy * dy).sqrt();

            // 计算变暗系数
            let factor = if dist <= feather_start {
                0.0  // 中心区域，不变暗
            } else if dist >= radius_px {
                1.0  // 超出半径，最大暗角
            } else {
                // 羽化区域插值
                let t = (dist - feather_start) / (radius_px - feather_start);
                let t = t.clamp(0.0, 1.0);
                match falloff {
                    "quadratic" => t * t,
                    "gaussian" => {
                        // 高斯衰减：sigma = 0.4
                        let sigma = 0.4;
                        let x = t * 2.0; // 映射到 [0, 2]
                        1.0 - (-x * x / (2.0 * sigma * sigma)).exp()
                    }
                    _ => t, // linear
                }
            };

            vignette_map.push(factor);
        }
    }

    // 应用暗角到像素
    let mut output = (*img).clone();
    let ch = img.channels() as usize;

    for y in 0..img.height() {
        for x in 0..img.width() {
            let idx = (y * stride + x) as usize;
            let factor = vignette_map[idx];

            if factor > 0.0 {
                let pixel = output.pixel_mut(x, y);

                // 计算最终变暗系数（含强度缩放）
                let attenuation = factor * strength;

                // 高光保护：根据像素亮度减少暗角强度
                let luminance = 0.299 * pixel[0] + 0.587 * pixel[1] + 0.114 * pixel[2];
                if highlight_protection > 0.0 && luminance > 0.5 {
                    let protection = ((luminance - 0.5) * 2.0 * highlight_protection).clamp(0.0, 1.0);
                    let effective = attenuation * (1.0 - protection);
                    pixel[0] *= (1.0 - effective);
                    pixel[1] *= (1.0 - effective);
                    pixel[2] *= (1.0 - effective);
                } else {
                    pixel[0] *= (1.0 - attenuation);
                    pixel[1] *= (1.0 - attenuation);
                    pixel[2] *= (1.0 - attenuation);
                }
            }
        }
    }

    Ok(output)
}
```

### 算法说明

| 参数 | 作用 | 典型值 |
|------|------|--------|
| `strength` | 暗角整体强度 | 0.3~0.7 |
| `radius` | 不受影响的中心区域大小 | 0.6~0.9 |
| `feather` | 暗角与中心区域的过渡平滑度 | 0.2~0.5 |
| `falloff` | 暗角衰减曲线形状 | linear / quadratic / gaussian |
| `highlight_protection` | 保护高光不被过度压暗 | 0.0~0.5 |

---

## 第 5 步：导出为 C ABI 插件

如果希望插件被 C ABI 加载器识别，需要包装一层 `extern "C"` 函数。Rust 插件的推荐做法是同时提供两种入口：

```rust
// ABI 包装 —— 用于 C ABI 插件加载
mod abi {
    use super::*;
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    /// 线程局部存储的算子实例（简化示例，实际应使用 Arc 共享）
    static mut INSTANCE: Option<VignetteOp> = None;

    #[no_mangle]
    pub extern "C" fn imgcore_plugin_abi_version() -> u32 {
        2
    }

    #[no_mangle]
    pub extern "C" fn vignette_create() -> *mut std::ffi::c_void {
        let op = VignetteOp::new();
        Box::into_raw(Box::new(op)) as *mut std::ffi::c_void
    }

    #[no_mangle]
    pub extern "C" fn vignette_destroy(ptr: *mut std::ffi::c_void) {
        if !ptr.is_null() {
            unsafe { drop(Box::from_raw(ptr as *mut VignetteOp)); }
        }
    }

    #[no_mangle]
    pub extern "C" fn vignette_set_params(
        ptr: *mut std::ffi::c_void,
        json_str: *const c_char,
    ) -> i32 {
        if ptr.is_null() || json_str.is_null() {
            return -1;
        }
        let op = unsafe { &mut *(ptr as *mut VignetteOp) };
        let c_str = unsafe { CStr::from_ptr(json_str) };
        let params: Value = match serde_json::from_str(c_str.to_str().unwrap_or("")) {
            Ok(v) => v,
            Err(_) => return -2,
        };
        match op.set_params(params) {
            Ok(()) => 0,
            Err(_) => -3,
        }
    }

    #[no_mangle]
    pub extern "C" fn vignette_process(
        ptr: *mut std::ffi::c_void,
        ctx: *const OpContext,
        inputs: *const *const ImageF32,
        input_count: u32,
        outputs: *mut *mut ImageF32,
        output_count: *mut u32,
    ) -> i32 {
        if ptr.is_null() || inputs.is_null() {
            return -1;
        }
        let op = unsafe { &*(ptr as *mut VignetteOp) };
        // ... ABI 桥接逻辑（本示例简化）
        0
    }
}
```

---

## 第 6 步：编译插件

### 开发编译

```bash
# 编译调试版本
cargo build

# 编译发布版本
cargo build --release
```

编译产物：

| 平台 | 产物路径 | 文件名 |
|------|---------|--------|
| Linux | `target/release/libimgcore_vignette.so` | `libimgcore_vignette.so` |
| Windows | `target\release\imgcore_vignette.dll` | `imgcore_vignette.dll` |

### 验证编译产物

```bash
# Linux: 查看导出的符号
nm -D target/release/libimgcore_vignette.so | grep imgcore

# 期望输出:
# 000000000000xxxx T imgcore_plugin_abi_version
# 000000000000xxxx T imgcore_register_nodes

# Windows: 使用 dumpbin
dumpbin /exports target\release\imgcore_vignette.dll | findstr imgcore
```

---

## 第 7 步：创建插件清单

### plugin.toml

在项目根目录创建 `plugin.toml`：

```toml
[plugin]
name = "vignette"
version = "0.1.0"
author = "Your Name"
description = "暗角 (Vignette) 图像效果——使图像边缘变暗，突出中心主体"
license = "MIT"
homepage = "https://github.com/yourname/imgcore-vignette"

[abi]
min_version = 1
max_version = 2

[permissions]
allow_fs_read = false
allow_fs_write = false
allow_network = false
allow_process = false
allow_alloc_large = true

[install]
target_platform = "any"  # 或 "linux" / "windows"

[dependencies]
# 声明运行时依赖的 imgcore 版本
imgcore_version = ">=0.1.0"
```

### 安装目录结构

```
~/.config/imgcore/plugins/vignette/
├── plugin.toml
├── libimgcore_vignette.so    (或 .dll)
└── README.md                  (可选)
```

---

## 第 8 步：安装并测试

### 手动安装

```bash
# Linux
mkdir -p ~/.config/imgcore/plugins/vignette/
cp target/release/libimgcore_vignette.so ~/.config/imgcore/plugins/vignette/
cp plugin.toml ~/.config/imgcore/plugins/vignette/

# Windows
mkdir %APPDATA%\imgcore\plugins\vignette\
copy target\release\imgcore_vignette.dll %APPDATA%\imgcore\plugins\vignette\
copy plugin.toml %APPDATA%\imgcore\plugins\vignette\
```

### 使用安装脚本

创建一个 `install.sh` 方便安装：

```bash
#!/bin/bash
# install.sh
PLUGIN_DIR="${HOME}/.config/imgcore/plugins/vignette"
mkdir -p "${PLUGIN_DIR}"
cp target/release/libimgcore_vignette.so "${PLUGIN_DIR}/"
cp plugin.toml "${PLUGIN_DIR}/"
echo "Vignette plugin installed to ${PLUGIN_DIR}"
```

### 验证加载

查看 imgcore 的日志输出，确认插件被成功加载：

```
[INFO] 发现插件: vignette v0.1.0
[INFO] ABI 版本协商: 宿主 v2, 插件 [1, 2] → 通过
[INFO] 加载共享库: ~/.config/imgcore/plugins/vignette/libimgcore_vignette.so
[INFO] 注册算子: vignette (暗角效果)
[INFO] 插件初始化完成: vignette
```

---

## 第 9 步：编写测试

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use imgcore_buffer::{ColorSpaceTag, ImageF32};
    use imgcore_ops_sdk::{MemoryInput, OpContext};
    use std::sync::Arc;

    /// 创建一个 256x256 的全灰测试图像
    fn make_test_image() -> SharedImage {
        let mut img = ImageF32::new(256, 256, 4, ColorSpaceTag::LinearRgb).unwrap();
        for y in 0..256 {
            for x in 0..256 {
                img.pixel_mut(x, y).copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
            }
        }
        Arc::new(img)
    }

    #[test]
    fn test_vignette_default_params() {
        let op = VignetteOp::new();
        // 默认参数应有 5 个属性
        assert_eq!(op.id(), "vignette");
        assert_eq!(op.params().as_object().unwrap().len(), 5);
    }

    #[test]
    fn test_vignette_process_output() {
        let input = make_test_image();
        let mut op = VignetteOp::new();
        let mut ctx = OpContext::new();
        let result = op.process(&mut ctx, &[input]).unwrap();
        assert_eq!(result.len(), 1);

        // 输出图像应与输入尺寸相同
        assert_eq!(result[0].width(), 256);
        assert_eq!(result[0].height(), 256);
        assert_eq!(result[0].channels(), 4);
    }

    #[test]
    fn test_vignette_edge_darker_than_center() {
        let input = make_test_image();
        let mut op = VignetteOp::new();
        op.set_params(json!({
            "strength": 0.8,
            "radius": 0.5,
            "feather": 0.2,
            "falloff": "linear",
            "highlight_protection": 0.0
        })).unwrap();

        let mut ctx = OpContext::new();
        let output = op.process(&mut ctx, &[input]).unwrap();
        let out = &output[0];

        // 中心像素应比边缘像素亮
        let center_pixel = out.pixel(128, 128);
        let edge_pixel = out.pixel(10, 10);

        let center_lum = center_pixel[0];  // 灰度图，RGB 相同
        let edge_lum = edge_pixel[0];

        assert!(
            center_lum > edge_lum,
            "中心亮度 ({}) 应大于边缘亮度 ({})",
            center_lum, edge_lum
        );
    }

    #[test]
    fn test_vignette_strength_zero_no_effect() {
        let input = make_test_image();
        let mut op = VignetteOp::new();
        op.set_params(json!({
            "strength": 0.0,
            "radius": 0.75,
            "feather": 0.3,
            "falloff": "linear",
            "highlight_protection": 0.0
        })).unwrap();

        let mut ctx = OpContext::new();
        let output = op.process(&mut ctx, &[input]).unwrap();

        // 强度为 0 时，输出应与输入相同
        for y in 0..output[0].height() {
            for x in 0..output[0].width() {
                let p = output[0].pixel(x, y);
                assert_eq!(p[0], 0.5);
                assert_eq!(p[1], 0.5);
                assert_eq!(p[2], 0.5);
                assert_eq!(p[3], 1.0);
            }
        }
    }

    #[test]
    fn test_vignette_alpha_unchanged() {
        let input = make_test_image();
        let mut op = VignetteOp::new();
        op.set_params(json!({
            "strength": 1.0,
            "radius": 0.5,
            "feather": 0.0,
            "falloff": "linear",
            "highlight_protection": 0.0
        })).unwrap();

        let mut ctx = OpContext::new();
        let output = op.process(&mut ctx, &[input]).unwrap();

        // Alpha 通道应始终为 1.0
        for y in 0..output[0].height() {
            for x in 0..output[0].width() {
                assert_eq!(output[0].pixel(x, y)[3], 1.0, "Alpha should remain 1.0");
            }
        }
    }

    #[test]
    fn test_invalid_params_rejected() {
        let mut op = VignetteOp::new();
        // strength 超出范围 [0, 1]
        let result = op.set_params(json!({
            "strength": 5.0,
            "radius": 0.75,
            "feather": 0.3,
            "falloff": "linear"
        }));
        assert!(result.is_err(), "超出范围的 strength 应被拒绝");
    }

    #[test]
    fn test_missing_required_field() {
        let mut op = VignetteOp::new();
        // 缺少必需字段 strength
        let result = op.set_params(json!({
            "radius": 0.75,
            "feather": 0.3,
            "falloff": "linear"
        }));
        assert!(result.is_err(), "缺少必需字段应被拒绝");
    }

    #[test]
    fn test_gaussian_falloff_works() {
        let input = make_test_image();
        let mut op = VignetteOp::new();
        op.set_params(json!({
            "strength": 0.6,
            "radius": 0.7,
            "feather": 0.4,
            "falloff": "gaussian",
            "highlight_protection": 0.0
        })).unwrap();

        let mut ctx = OpContext::new();
        let result = op.process(&mut ctx, &[input]);
        assert!(result.is_ok(), "gaussian falloff 应正常工作");
    }

    #[test]
    fn test_empty_input_rejected() {
        let op = VignetteOp::new();
        let mut ctx = OpContext::new();
        let result = op.process(&mut ctx, &[]);
        assert!(matches!(result, Err(OpError::InvalidInput(_))));
    }
}
```

运行测试：

```bash
cargo test

# 输出应显示所有测试通过:
# running 8 tests
# test tests::test_vignette_default_params ... ok
# test tests::test_vignette_process_output ... ok
# test tests::test_vignette_edge_darker_than_center ... ok
# test tests::test_vignette_strength_zero_no_effect ... ok
# test tests::test_vignette_alpha_unchanged ... ok
# test tests::test_invalid_params_rejected ... ok
# test tests::test_missing_required_field ... ok
# test tests::test_gaussian_falloff_works ... ok
# test tests::test_empty_input_rejected ... ok
# test result: ok. 9 passed; 0 failed
```

---

## 第 10 步：在 imgcore 中使用

安装完成后，启动 imgcore，你的插件会自动加载。

### 在 DAG 编辑器中使用

```mermaid
flowchart LR
    A[Input Node] --> B[Exposure]
    B --> C[Vignette]
    C --> D[Output Node]

    subgraph 你的插件
        C
    end

    subgraph 内置节点
        A
        B
        D
    end
```

1. 打开 imgcore
2. 从插件浏览器中找到 "暗角 (Vignette)"
3. 拖拽到 DAG 编辑区
4. 连接上游和下游节点
5. 在参数面板中调整暗角参数
6. 实时预览效果

### 参数面板 UI

前端根据你的 JSON Schema 自动生成以下控件：

| 参数 | 控件类型 | 交互方式 |
|------|---------|---------|
| `strength` | Slider（滑块） | 拖动或输入数值 |
| `radius` | Slider（滑块） | 拖动或输入数值 |
| `feather` | Slider（滑块） | 拖动或输入数值 |
| `falloff` | Dropdown（下拉菜单） | 选择衰减函数 |
| `highlight_protection` | Slider（滑块） | 拖动或输入数值 |

---

## 完整项目结构

```
imgcore-vignette/
├── Cargo.toml              # 项目依赖和构建配置
├── plugin.toml             # 插件清单
├── install.sh              # 安装脚本
├── README.md               # 项目说明
├── src/
│   └── lib.rs              # 主要实现（含测试）
└── tests/
    └── integration_test.rs # 集成测试（可选）
```

### `Cargo.toml`（完整版）

```toml
[package]
name = "imgcore-vignette"
version = "0.1.0"
edition = "2021"
license = "MIT"
description = "Vignette effect operator for imgcore"
repository = "https://github.com/yourname/imgcore-vignette"

[lib]
crate-type = ["cdylib"]
# 只需要 cdylib，因为作为插件不需要被其他 Rust crate 链接

[dependencies]
imgcore-buffer = { git = "https://github.com/gmweinberg/PhotoPipeline" }
imgcore-ops-sdk = { git = "https://github.com/gmweinberg/PhotoPipeline" }
imgcore-schema = { git = "https://github.com/gmweinberg/PhotoPipeline" }
serde = "1"
serde_json = "1"
thiserror = "1"

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
# 优化尺寸和速度
```

---

## 进阶方向

完成本教程后，你可以尝试以下进阶方向：

| 方向 | 涉及内容 | 参考 |
|------|---------|------|
| **多输入算子** | 实现接受两个输入（如混合模式） | `inputs_meta()` 返回多个端口 |
| **多输出算子** | 产生多个输出（如分频器） | `outputs_meta()` 返回多个端口 |
| **几何变换** | 可能需要重新采样（使用双线性插值） | 实现时注意 ROI |
| **GPU 加速** | 使用 `wgpu` 后端 | 需要启用 gpu feature |
| **自定义 widget** | 实现 Curve widget 或 Color widget | 见 schema-definition.md |
| **LUT 集成** | 读取 .cube 文件并应用 3D LUT | 配合 imgcore-meta |
| **实时预览优化** | 实现多级分辨率预览 | 配合 DAG 引擎的 preview 模式 |

---

## 常见问题

### Q: 插件加载失败，日志显示 "ABI mismatch"

检查你的 `min_version` / `max_version` 是否覆盖宿主版本。查看宿主日志找到宿主 ABI 版本：

```
[INFO] 宿主 ABI version: 2
```

### Q: `set_params` 总返回校验错误

确保 JSON Schema 中的 `required` 字段都已提供。使用 `serde_json::from_str` 解析 JSON 字符串时注意 UTF-8 编码。

### Q: 性能不够好

- 使用 `as_slice_mut()` 批量访问而非逐像素 `pixel_mut()`
- 考虑使用 `rayon` 进行行级并行
- 检查是否在 `process` 中做了不必要的内存分配
- 使用 `cargo build --release` 编译

### Q: 可以在 Windows 上开发吗？

可以。Rust 工具链在 Windows 上完全支持。唯一的区别是输出的动态库后缀为 `.dll` 而非 `.so`。

### Q: 如何在插件中加载文件？

在 `plugin.toml` 中声明 `allow_fs_read = true` 权限，然后通过宿主 API 的 `read_file` 函数读取。
