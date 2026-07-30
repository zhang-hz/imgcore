# 快速开始

本指南帮助你在 10 分钟内完成安装、启动并处理第一张照片。imgcore 是一款对标 Darktable / RAW Therapee 的专业开源图像处理平台，支持完整的 DAG 节点式编辑管线、硬件加速批处理和四级覆盖系统。

---

## 系统要求

### 支持的操作系统

| 操作系统 | 最低版本 | 架构 |
|---------|---------|------|
| Linux (Ubuntu/Debian) | 22.04+ | x86_64 |
| Linux (Fedora/Arch) | 最新稳定版 | x86_64 |
| Windows | 10 21H2+ | x86_64 |
| macOS ** | 13+ | Apple Silicon / Intel |

> ** macOS 支持计划在 SP5+ 版本中提供，当前已验证平台为 Linux 和 Windows。

### 硬件要求

| 硬件 | 最低配置 | 推荐配置 |
|------|---------|---------|
| CPU | 4 核 2.5 GHz | 8 核 3.0 GHz+ |
| 内存 | 8 GB | 32 GB |
| 显卡 | 支持 OpenGL 3.3 | 支持 Vulkan 1.2 |
| 磁盘 | 500 MB（应用）+ 数据空间 | NVMe SSD |
| 显示器 | 1280x720 | 1920x1080+ |

### 核心依赖

imgcore 依赖以下系统库：

- **libraw** (0.21+) — RAW 格式解码
- **libjxl** (0.8+) — JPEG-XL 编码/解码
- **libheif** (1.15+) — HEIF/AVIF 格式支持
- **libdav1d** — AVIF 解码加速
- **lcms2** (2.14+) — ICC 色彩管理
- **libwebp** — WebP 格式支持
- **libssl** — 安全通信
- **webkit2gtk-4.1** — Tauri 2 WebView (Linux)

---

## 安装

### Linux (Ubuntu/Debian)

从 [GitHub Releases](https://github.com/gmweinberg/PhotoPipeline/releases) 下载 `.deb` 或 `.AppImage` 包进行安装：

```bash
# 方式一：deb 包安装
sudo dpkg -i imgcore_0.1.0_amd64.deb

# 方式二：AppImage（无需安装）
chmod +x imgcore_0.1.0_amd64.AppImage
./imgcore_0.1.0_amd64.AppImage
```

如果需要从源码构建，请先安装构建依赖：

```bash
sudo apt-get install -y \
  lcms2-dev libraw-dev libjxl-dev libheif-dev \
  libdav1d-dev libwebp-dev libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev \
  libayatana-appindicator3-dev librsvg2-dev
```

### Windows

从 GitHub Releases 下载安装程序 `imgcore_0.1.0_x64-setup.exe`，双击运行并按向导完成安装。

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/gmweinberg/PhotoPipeline.git
cd PhotoPipeline

# 安装 cargo-make
cargo install cargo-make

# 开发模式启动（自动构建后端 + 前端）
cargo make dev

# 或手动构建发布版本
cargo make release
```

构建完成后，可执行文件位于 `src-tauri/target/release/imgcore`。

---

## 首次启动

### 启动应用

安装完成后，通过以下方式启动 imgcore：

- **Linux AppImage**: 双击或在终端运行 `./imgcore_*.AppImage`
- **Linux deb**: 从应用菜单搜索 "imgcore"
- **Windows**: 从开始菜单启动
- **开发模式**: 运行 `cargo make dev` 后自动打开

### 启动流程

首次启动时，imgcore 会执行以下初始化步骤：

```mermaid
flowchart TD
    A[启动应用] --> B[Tauri 壳层初始化]
    B --> C[加载 Rust 后端]
    C --> D[初始化 AppState]
    D --> E[加载持久化状态文件]
    E --> F{状态文件存在?}
    F -->|是| G[恢复上次会话]
    F -->|否| H[创建默认状态]
    G --> I[注册内置算子]
    H --> I
    I --> J[初始化缩略图缓存]
    J --> K[加载 Web 前端]
    K --> L[前端 Store 初始化]
    L --> M[读取文件库列表]
    M --> N[读取分组信息]
    N --> O[读取设置]
    O --> P[进入 Develop 视图]
    P --> Q[就绪 - 等待用户操作]
```

**状态文件位置**：

| 平台 | 路径 |
|------|------|
| Linux | `~/.imgcore/state.json` |
| Windows | `%USERPROFILE%\.imgcore\state.json` |

应用状态每 5 秒自动保存一次，关闭时也会触发保存，确保最多丢失 5 秒的数据。

### 初始界面

首次启动后，你将看到 imgcore 的主界面。默认进入 **Develop**（编辑）视图，界面分为三个主要区域：

```
┌──────────────────────────────────────────────────────────────┐
│  TitleBar: imgcore  |  Library  |  Develop  |  Batch  |  ⚙️  │
├──────────┬───────────────────────────────────┬──────────────┤
│          │                                   │              │
│ Filmstrip│         PreviewCanvas              │ Parameter   │
│ (缩略图)  │         (图像预览区)               │ Panel       │
│          │                                   │ (参数面板)   │
│ 240px    │         可调整大小                  │ 280px       │
│          │                                   │              │
├──────────┴───────────────────────────────────┴──────────────┤
│  StatusBar: 24 images | RAM: 1.2GB | 66% | sRGB | 32-bit   │
└──────────────────────────────────────────────────────────────┘
```

- **左侧（Filmstrip）**: 显示文件缩略图列表，支持排序、筛选、分组
- **中央（PreviewCanvas）**: 显示当前选中照片的预览，支持缩放和平移
- **右侧（ParameterPanel）**: 显示选中 DAG 节点的可调参数

---

## 打开第一张照片

### 方式一：通过文件选择器

1. 点击 **TitleBar** 上的文件夹图标按钮，或使用快捷键 `Ctrl+O`
2. 在系统文件选择器中导航到包含照片的文件夹
3. 选择一张或多张照片，点击"打开"
4. 缩略图将出现在左侧 Filmstrip 面板中

### 方式二：拖放导入

1. 打开文件管理器，找到你的照片
2. 直接拖拽文件到 imgcore 窗口
3. 窗口会显示全屏高亮覆盖层，提示"Drop images to import"
4. 释放鼠标，文件自动导入

### 方式三：通过导入按钮

在 Filmstrip 面板顶部有一个"导入"按钮（或者使用快捷键 `Ctrl+I`），点击后弹出文件选择器。

### 支持的文件格式

| 类别 | 格式 |
|------|------|
| RAW | DNG, CR2, CR3, NEF, NRW, ARW, SR2, RAF, ORF, PEF, RW2, X3F |
| 标准图像 | JPEG, PNG, TIFF, WebP |
| 下一代格式 | JPEG-XL, AVIF, HEIF |
| 其他 | BMP, PNM, PPM, PGM, PBM |

> 目前仅支持单张照片导入。批量导入功能已经在路线图中。

### 缩略图显示

文件导入后，Filmstrip 面板会依次执行以下操作：

```mermaid
sequenceDiagram
    participant User as 用户
    participant Filmstrip as Filmstrip面板
    participant Backend as Rust后端
    participant Cache as 缩略图缓存

    User->>Filmstrip: 拖放/导入文件
    Filmstrip->>Backend: invoke('add_files', paths)
    Backend-->>Filmstrip: 返回 FileEntry[]
    Filmstrip->>Backend: invoke('read_thumbnails', file_ids, 'small')
    Backend->>Cache: get_or_generate(file_id, 256)
    alt 缓存命中
        Cache-->>Backend: 返回缓存缩略图
    else 缓存未命中
        Backend->>Backend: 解码RAW/图像
        Backend->>Backend: 缩放到256x256
        Backend->>Backend: 应用EXIF Orientation
        Backend->>Cache: 存入LRU缓存
        Cache-->>Backend: 返回缩略图
        Backend->>Filmstrip: emit('thumbnail_ready')
    end
    Backend-->>Filmstrip: 返回 ImageF32[]
    Filmstrip->>Filmstrip: 渲染缩略图卡片
    Filmstrip->>User: 显示缩略图网格
```

缩略图以 60x60px 的卡片形式呈现在 Filmstrip 中，点击即可选中照片并在中央预览区显示。

---

## 基础编辑工作流

### 选择照片

在 Filmstrip 中点击任意缩略图，照片会在中央预览区打开。选中后缩略图会带有蓝色边框。

### 添加编辑节点

编辑照片需要向 DAG（有向无环图）管线中添加处理节点：

1. 将鼠标悬停在中央预览区上方的 **PipelineEditor** 区域
2. 从左侧的 **PluginBrowser**（插件浏览器）中找到要添加的算子
3. 拖拽算子卡片到 PipelineEditor 画布中释放
4. 节点即被添加到管线中

你通常需要先添加一个 **Image Input** 节点作为输入端，然后连接各种处理节点，最后添加 **File Output** 节点作为输出端。

> 关于 DAG 编辑器的完整使用方法，请参阅《管线编辑》一章。

### 调整参数

选中画布中的某个节点后，右侧的 **ParameterPanel** 会显示该节点的所有可调参数。每个参数的控件类型由后端 JSON Schema 自动决定：

- **滑块** — 拖动调整数值（如曝光度 EV）
- **数值输入** — 精确输入数字（如裁剪坐标）
- **下拉菜单** — 选择枚举值（如输出格式）
- **开关** — 启用/禁用布尔值
- **色调曲线** — 拖拽控制点调整曲线
- **文件路径** — 选择输入输出路径

调整参数时，预览区会实时更新（使用智能防抖策略：拖拽中 50ms 刷新，停止后 300ms 刷新）。

### 基本工作流示例

以下是一个典型的调色工作流：

```mermaid
flowchart LR
    A[Image Input<br/>输入照片] --> B[White Balance<br/>白平衡]
    B --> C[Exposure<br/>曝光度]
    C --> D[Tone Curve<br/>色调曲线]
    D --> E[Contrast/Sat<br/>对比度/饱和度]
    E --> F[Color Space<br/>色彩空间]
    F --> G[Crop/Rotate<br/>裁剪/旋转]
    G --> H[File Output<br/>输出文件]
```

1. **Image Input** — 选择要处理的照片
2. **White Balance** — 调整色温和色调
3. **Exposure** — 调整曝光补偿
4. **Tone Curve** — 精细调整影调
5. **Contrast/Sat/Vibrance** — 调整对比度和饱和度
6. **Color Space** — 设置输出色彩空间
7. **Crop/Rotate/Flip** — 裁剪和旋转
8. **File Output** — 指定输出路径和格式

---

## 保存和输出

### 保存管线预设

如果你希望将当前编辑管线保存下来供以后使用：

1. 点击 PipelineEditor 工具栏中的保存按钮
2. 输入预设名称
3. 预设以 JSON 格式保存在 `~/.imgcore/presets/` 目录中

### 导出单张照片

在当前照片编辑完成后：

1. 确保 DAG 末端连接了 **File Output** 节点
2. 在 File Output 节点中设置输出路径和格式
3. 参数变化自动触发管线执行，结果自动写入文件

### 批量处理多张照片

切换到 **Batch** 视图：

1. 在 Batch 视图中选择预设（包含完整 DAG 的编辑方案）
2. 添加要处理的照片到队列
3. 设置输出目录
4. 点击 "Start Batch" 开始批处理
5. 实时监控进度、查看日志

> 详见《批处理》一章。

---

## 常见问题

### 应用无法启动

**问题**: 点击图标后应用无反应。  
**解决**: 在终端中运行应用查看错误输出。常见原因包括：
- 缺少系统依赖（见上方的系统依赖列表）
- GPU 驱动不兼容
- 磁盘空间不足

### RAW 文件不显示缩略图

**问题**: 导入 RAW 文件后缩略图为灰色占位。  
**解决**: 
- 检查 libraw 是否正确安装
- 部分相机型号可能需要更新 libraw 版本
- 首次生成缩略图需要时间，对于大文件可能需要几秒钟

### 预览卡顿

**问题**: 调整参数时预览响应缓慢。  
**解决**:
- 降低预览图像分辨率（未来版本将支持代理预览）
- 减少 DAG 中节点数量
- 检查系统内存是否充足
- 在设置中调整防抖延迟

### 找不到某个控件

**问题**: 在参数面板中找不到某个预期控件。  
**原因**: imgcore 的参数控件由后端 JSON Schema 自动生成。如果 schema 中没有定义该参数，则不会显示。某些高级控件（如 Brush、MaskHls）需要算子明确声明 widget 类型。

### 如何重置所有设置

删除状态文件即可重置：

```bash
rm -rf ~/.imgcore
```

> 注意：此操作将删除所有预设、文件库记录和设置，但不会影响你的原始照片文件。

---

## 下一步

完成快速开始后，建议按以下路径继续学习：

| 章节 | 预计时间 | 适合读者 |
|------|---------|---------|
| [界面导览](./interface) | 10 分钟 | 新用户 |
| [管线编辑](./pipeline-editing) | 15 分钟 | 核心功能用户 |
| [文件管理](./file-management) | 10 分钟 | 需要管理大量照片的用户 |
| [预览与对比](./preview) | 10 分钟 | 调色工作流 |
| [批处理](./batch-processing) | 10 分钟 | 批量处理工作流 |
| [四级覆盖系统](./override-system) | 15 分钟 | 高级用户 |
| [设置与快捷键](./settings) | 5 分钟 | 所有用户 |

---

## 获取帮助

- **GitHub Issues**: [github.com/gmweinberg/PhotoPipeline/issues](https://github.com/gmweinberg/PhotoPipeline/issues)
- **文档首页**: 返回[用户指南索引](../guide/)
- **快捷键**: 在应用中按 `?` 键查看快捷键帮助
