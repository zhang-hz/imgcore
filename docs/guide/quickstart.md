# 快速入门

> 最后更新：2026-07-31
> 适用版本：0.1.0
> 相关主题：[术语表](glossary.md) · [Library 模式](library.md) · [Develop 模式](develop.md) · [Batch 模式](batch.md)

## 概述

imgcore 是一款面向专业摄影师的开源图像处理平台，对标 Darktable / RAW Therapee。它以 DAG（有向无环图）节点式管线为核心，支持 RAW 解码、无损编辑、硬件加速批处理和四级覆盖系统，并提供 Library / Develop / Batch 三种工作模式。

本指南帮助您在 5 分钟内完成环境搭建、启动应用，并走完第一次完整的图像处理流程：**导入图片 → 进入调色模式 → 调节参数 → 批量导出**。

## 前提条件

在开始之前，请确认您的环境满足以下要求：

| 项目 | 要求 |
|------|------|
| 操作系统 | Linux (Ubuntu 22.04+) 或 Windows 10+ |
| Rust | stable 工具链（含 `cargo`） |
| Node.js | 18+（含 `npm`） |

> 说明：macOS 支持计划在后续版本（SP5+）中提供，当前已验证平台为 Linux 和 Windows。若您只需要运行已发布的安装包（`.deb` / `.AppImage` / `.exe`），则无需安装 Rust 与 Node.js。

## 安装

### 1. 克隆仓库

```bash
git clone https://github.com/gmweinberg/PhotoPipeline.git
cd PhotoPipeline
```

### 2. 安装依赖

**Linux (Ubuntu/Debian)** — 安装系统库：

```bash
sudo apt-get install -y \
  lcms2-dev libraw-dev libjxl-dev libheif-dev \
  libdav1d-dev libwebp-dev libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev \
  libayatana-appindicator3-dev librsvg2-dev
```

**Rust 工具链** — 安装组件（如尚未安装 `cargo-make`，一并安装）：

```bash
rustup component add clippy rustfmt
cargo install cargo-make
```

**Node.js 依赖** — 安装前端依赖：

```bash
cd frontend && npm install && cd ..
```

> **Windows**：需要安装 [VS Build Tools (C++)](https://visualstudio.microsoft.com/visual-cpp-build-tools/)、[WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) 与 Rust 工具链，然后在项目根目录执行 `cargo install cargo-make` 和 `cd frontend && npm install`。

### 3. 启动开发环境

```bash
cargo make dev
```

该命令会自动构建 Rust 后端与前端，并打开应用窗口。首次构建需要数分钟，请耐心等待。

> **故障排查**：启动后若提示 "Backend unavailable"，请确认 `cargo make dev` 进程仍在运行（详见[常见问题](faq.md)）。

## 第一次图像处理（5 分钟）

### 1. 导入图片

1. 点击 Filmstrip 面板顶部的 **Import** 按钮（快捷键 `Ctrl+I`）
2. 在文件对话框中选择一张或多张图片（支持 RAW / JPEG / PNG / TIFF 等格式）
3. 图片出现在左侧胶片带（Filmstrip）中，缩略图异步生成

> 也可以直接将文件拖拽到应用窗口完成导入。

### 2. 进入调色模式

1. 点击图片缩略图 — 自动切换到 **Develop** 模式
2. 从左侧 **插件列表**（PluginBrowser）拖拽 **Exposure** 算子到管线编辑器画布
3. 将 **Image Input** 节点的输出端口连接到 **Exposure** 节点的输入端口（从右侧圆形输出端口拖到左侧圆形输入端口）

### 3. 调节参数

1. 点击管线中的 **Exposure** 节点
2. 在右侧参数面板（ParameterPanel）拖动 **Exposure** 滑块
3. 预览窗口实时更新（拖拽中 50ms 刷新，停止后 300ms 刷新）

> 如需更多调整，可继续添加 White Balance、Tone Curve 等节点，方法相同。

### 4. 批量导出

1. 返回 **Library** 模式（快捷键 `Ctrl+1`）
2. 选择多张图片（`Ctrl+Click` 多选）
3. 点击 **Send to Batch** 按钮，将选中图片加入批处理队列（自动切换到 Batch 模式）
4. 在 **Batch** 模式中点击 **Start** 开始批处理，并实时监控进度

> 批处理会为队列中的每张图片应用相同的 DAG 管线（预设），处理完成后输出到指定目录。

## 常见问题

| 问题 | 解决方案 |
|------|----------|
| 无法连接后端 | 检查 `cargo make dev` 是否正在运行；确认后重启应用 |
| 无法导入 RAW | 确认 libraw 已安装（`sudo apt-get install libraw-dev`） |
| 预览无响应 | 点击重试按钮或重启应用；确认系统内存充足 |

更多问题请参阅[常见问题](faq.md)。

## 下一步

- [Library 模式指南](library.md) — 文件管理
- [Develop 模式指南](develop.md) — 管线编辑
- [Batch 模式指南](batch.md) — 批量处理
