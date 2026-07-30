# 总体架构

> 本文档面向希望深入理解 imgcore 系统分层的开发者、架构师和技术决策者。描述了三层进程架构、层间通信机制和核心架构原则。

## 架构全景

imgcore 采用 **三层进程架构**，将系统拆分为前端渲染层、Tauri Shell 桥接层和后端引擎层。三个进程各自运行在独立的原生线程/进程中，通过定义良好的 IPC 接口进行通信。

```mermaid
flowchart TB
    subgraph Frontend["前端进程 (WebView)"]
        UI["React 19 + Fluent UI<br/>~60 个组件"]
        Stores["Zustand 7 个状态分片"]
        Widgets["14 种参数控件"]
        Editor["React Flow DAG 编辑器"]
    end

    subgraph Shell["Tauri Shell 进程 (Rust)"]
        Router["Tauri 2 命令路由<br/>22 个 #[tauri::command]"]
        Events["事件系统<br/>6 种 AppEvent"]
        AppState["AppStateHandle<br/>RwLock<AppState>"]
    end

    subgraph Backend["后端引擎进程 (Rust 线程池)"]
        IO["imgcore-io<br/>编解码引擎"]
        DAG["imgcore-dag<br/>DAG 图调度器"]
        Tasks["imgcore-tasks<br/>批处理调度器"]
        Pipeline["内置算子管线<br/>10+ 算子"]
        Thumb["imgcore-thumb<br/>缩略图缓存"]
        Color["imgcore-color<br/>色彩管理"]
        Meta["imgcore-meta<br/>EXIF/XMP 元数据"]
        Plugin["imgcore-plugin<br/>插件加载器"]
    end

    Frontend <-->|"IPC invoke/event"| Shell
    Shell <-->|"Rust 函数调用"| Backend

    style Frontend fill:#1a73e8,color:#fff
    style Shell fill:#34a853,color:#fff
    style Backend fill:#ea4335,color:#fff
```

### 架构原则

1. **单向数据流**：数据从前端发出，经 Shell 路由到后端处理，结果通过事件系统推回前端。不存在反向直接调用。
2. **进程隔离**：前端运行在 WebView 沙箱中，后端引擎拥有完整的文件系统和计算资源访问权限。Shell 是两者之间的唯一桥梁。
3. **异步非阻塞**：后端所有 I/O 操作和计算调度均为异步，前端 UI 线程永不阻塞。
4. **可替换前端**：Tauri Shell 仅暴露标准化的命令和事件接口，理论上可以替换为 CLI、Web 或其他 GUI 框架。

## 第一层：前端进程 (Frontend)

### 职责

前端进程运行在 Tauri 2 托管的 WebView 中，负责所有用户交互、可视化编辑和本地状态管理。它不执行任何图像处理——所有像素操作必须通过 Shell 转发到后端。

### 技术栈

| 组件 | 技术 | 版本 | 用途 |
|------|------|------|------|
| 框架 | React | 19 | 声明式 UI 构建 |
| 语言 | TypeScript | 5.6 | 类型安全的前端逻辑 |
| 构建 | Vite | 5.4 | 开发服务器与打包 |
| 组件库 | Fluent UI | 9.56 | 微软设计系统组件 |
| 图标 | Fluent UI Icons | 2.0 | 统一图标体系 |
| 状态管理 | Zustand | 5.0 | 轻量级状态分片 |
| 不可变更新 | Immer | 10.1 | 简化状态更新 |
| DAG 编辑 | React Flow (xyflow) | 12.0 | 节点图编辑器 |
| 测试 | Vitest | 4.1 | 单元测试 |
| E2E | Playwright | 1.62 | 端到端测试 |
| Tauri API | @tauri-apps/api | 2.0 | 与 Shell 通信 |

### 组件架构

前端采用**容器-组件**模式，将页面拆分为逻辑容器和纯展示组件。整个组件树约 60 个组件，按功能域分组：

```mermaid
flowchart TB
    App --> TitleBar
    App --> MainArea
    App --> StatusBar

    MainArea -->|mode=edit| EditLayout
    MainArea -->|mode=batch| BatchLayout

    EditLayout --> LeftPanel
    EditLayout --> CenterPanel
    EditLayout --> RightPanel

    LeftPanel --> FilmstripPanel
    LeftPanel --> PluginBrowser

    CenterPanel --> PipelineEditor
    CenterPanel --> PreviewView

    RightPanel --> ParameterPanel
    RightPanel --> ControlPanel

    BatchLayout --> BatchQueue
    BatchLayout --> BatchProgress
    BatchLayout --> BatchControls
    BatchLayout --> BatchLog
```

### 状态分片

前端将全局状态拆分为 7 个独立的 Zustand store，每个 store 拥有自己的类型定义、操作方法和订阅机制：

| Store | 职责 | 关键状态 |
|-------|------|---------|
| `useAppStore` | 应用元状态 | 当前模式(edit/batch)、文件库、选中文件 |
| `usePipelineStore` | DAG 编辑状态 | 节点列表、选中节点、边、历史栈(undo/redo) |
| `useFilmstripStore` | 缩略图面板状态 | 选中 ID 集合、排序、过滤、多选模式 |
| `usePluginStore` | 插件浏览器状态 | 已安装插件列表、搜索关键词 |
| `useOverrideStore` | 四级覆盖系统 | Pin/Instance/Library/Global 四级 Override |
| `useSettingsStore` | 应用设置 | 主题、语言、快捷键、性能选项 |
| `useBatchStore` | 批处理状态 | 队列、进度、日志、取消令牌 |

### 键盘快捷键体系

前端实现了 24+ 个键盘快捷键，涵盖模式切换、节点编辑、文件操作、视图控制、缩放等操作。快捷键绑定通过 `useKeyboard` 钩子集中管理，支持 `Ctrl`/`Shift` 修饰键组合。

## 第二层：Tauri Shell (桥接层)

### 职责

Tauri Shell 是一个轻量级的 Rust 二进制程序（`imgcore-tui` crate），承担以下核心职责：

1. **进程生命周期管理**：启动 WebView 窗口、初始化后端引擎、管理应用生命周期。
2. **命令路由**：将前端的 IPC invoke 调用路由到对应的后端逻辑。
3. **事件分发**：将后端的异步事件推送到前端。
4. **状态持有**：持有应用级状态（`AppStateHandle`），作为前后端共享状态的权威来源。
5. **日志与监控**：初始化 tracing 日志系统，输出结构化 JSON 日志。

### 核心类型

```rust
// AppStateHandle 是前后端共享的状态容器
pub struct AppStateWrapper(pub AppStateHandle);

pub struct AppStateHandle {
    pub state: RwLock<AppState>,           // 应用状态
    pub registry: IoRegistry,              // 文件格式注册表
    pub thumb_gen: ThumbnailGenerator,     // 缩略图生成器
    pub batch_scheduler: BatchScheduler,   // 批处理调度器
}
```

### 命令清单 (v2 API，9 域 56 个命令)

命令按功能域分为 9 组，采用 REST-style `{domain}.{action}` 命名：

**文件管理 (10 个) — `files.`**
- `files.list` — 列出文件库中的所有文件
- `files.add` — 向文件库添加文件
- `files.remove` — 从文件库移除文件
- `files.read` — 读取文件为图像数据+元数据
- `files.thumbnails` — 批量读取缩略图（Tiny/Small/Medium/Large 四级尺寸）
- `files.metadata` — 获取文件的完整元数据（EXIF、标签、GPS）
- `files.histogram` — 获取文件的 RGB 直方图
- `files.set_rating` — 设置文件评级（1-5 星）
- `files.set_tags` — 设置文件用户标签
- `files.open_dialog` — 打开原生文件对话框

**算子/插件 (3 个) — `operators.`**
- `operators.list` — 列出所有可用算子（14 个内置算子）
- `operators.categories` — 获取算子分类（7 个类别+色标）
- `operators.schema` — 获取指定算子的 JSON Schema（驱动控件渲染）

**DAG 管线 (18 个) — `pipeline.`**
- `pipeline.get_graph` — 获取当前 DAG 图状态
- `pipeline.set_graph` — 设置当前 DAG 图状态
- `pipeline.save` — 命名保存当前管线为预设
- `pipeline.load` — 加载已保存的管线预设
- `pipeline.add_node` — 向 DAG 图添加算子节点
- `pipeline.remove_node` — 从 DAG 图移除节点
- `pipeline.connect_nodes` — 连接两个节点的端口
- `pipeline.disconnect_nodes` — 断开两个节点的连线
- `pipeline.rename_node` — 重命名节点
- `pipeline.copy_node` — 复制节点数据到剪贴板
- `pipeline.duplicate_node` — 复制并粘贴节点
- `pipeline.toggle_node` — 启用/禁用节点
- `pipeline.set_params` — 设置节点参数并触发重算
- `pipeline.get_params` — 读取节点当前参数
- `pipeline.execute` — 异步执行 DAG 管线
- `pipeline.validate` — 验证 DAG 管线完整性
- `pipeline.status` — 查询 DAG 执行状态
- `pipeline.logs` — 获取 DAG 错误日志

**文件分组 (7 个) — `groups.`**
- `groups.list` — 列出所有文件分组
- `groups.create` — 创建新分组
- `groups.remove` — 删除分组
- `groups.rename` — 重命名分组
- `groups.add_files` — 向分组添加文件
- `groups.remove_files` — 从分组移除文件
- `groups.set_color` — 设置分组色标

**管线预设 (3 个) — `presets.`**
- `presets.list` — 列出所有已保存预设
- `presets.get` — 获取预设详情
- `presets.save` — 保存/更新预设

**批处理 (7 个) — `batch.`**
- `batch.start` — 启动批处理任务
- `batch.cancel` — 取消正在运行的批处理
- `batch.pause` — 暂停批处理
- `batch.resume` — 恢复暂停的批处理
- `batch.status` — 查询批处理完整状态（队列、进度、计时、ETA）
- `batch.retry` — 重试批处理中失败的文件
- `batch.params` — 获取/设置批处理参数

**图像预览 (3 个) — `preview.`**
- `preview.request` — 请求异步渲染预览图像
- `preview.status` — 查询预览渲染状态
- `preview.cancel` — 取消正在进行的预览渲染

**应用设置 (2 个) — `settings.`**
- `settings.get` — 获取全部应用设置（21 个字段）
- `settings.set` — 保存应用设置

**系统状态 (4 个) — `system.`**
- `system.ping` — 后端健康检测（返回版本+运行时间）
- `system.info` — 系统资源信息（内存、缓存）
- `system.diagnostics` — 诊断信息（DAG 状态、缓存命中率、任务队列）
- `system.geocode` — 地理编码查询（坐标↔地址）

### 事件系统 (v2 API，6 种事件)

后端通过 Tauri 事件系统向前端推送异步通知，共 6 种事件类型，统一在 `app_event` 通道上通过 `kind` 字段区分：

```rust
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    BatchProgress { batch_id, state, done, total, success, failed, current_file, stages, elapsed_sec, eta_sec },
    PreviewUpdated { node_id, image_id, status, image_url },
    ThumbnailReady { file_id, size, image_id },
    LogError { file_id, error, severity, timestamp },
    StateChanged { state_kind },
    SettingsChanged,
}
```

| 事件 variant | 说明 | 新扩展字段 |
|-------------|------|-----------|
| `batch_progress` | 批处理进度更新 | `stages`（分阶段进度）、`elapsed_sec`、`eta_sec` |
| `preview_updated` | 预览图像已更新 | `image_url`（结果图片 URL） |
| `thumbnail_ready` | 缩略图生成完成 | — |
| `log_error` | 错误日志推送 | `severity`（严重级别）、`timestamp`（时间戳） |
| `state_changed` | 后端状态变更通知 | — |
| `settings_changed` | 设置被修改通知 | — |

## 第三层：后端引擎 (Backend)

### 职责

后端引擎是 imgcore 的计算核心，执行所有像素级操作、文件编解码、元数据解析和批处理调度。它由 15 个 Rust crate 组成，按依赖层次组织。

### 核心引擎组件

```mermaid
flowchart LR
    subgraph Infrastructure["基础设施层"]
        Buffer["imgcore-buffer<br/>像素缓存"]
        Schema["imgcore-schema<br/>参数模式"]
    end

    subgraph SDK["算子 SDK 层"]
        OpsSDK["imgcore-ops-sdk<br/>算子开发工具"]
    end

    subgraph Core["核心引擎层"]
        Color["imgcore-color<br/>色彩管理"]
        Meta["imgcore-meta<br/>EXIF/XMP"]
        GPS["imgcore-gps<br/>GPS 解析"]
        DAG["imgcore-dag<br/>DAG 调度器"]
        Ops["imgcore-ops-builtin<br/>10+ 内置算子"]
        Plugin["imgcore-plugin<br/>插件加载器"]
    end

    subgraph App["应用层"]
        State["imgcore-state<br/>应用状态"]
        IO["imgcore-io<br/>文件编解码"]
        Tasks["imgcore-tasks<br/>任务调度"]
        Thumb["imgcore-thumb<br/>缩略图"]
    end

    subgraph Shell["Shell 层"]
        TUI["imgcore-tui<br/>Tauri 壳"]
    end

    subgraph Test["测试工具"]
        TestUtils["imgcore-test-utils<br/>测试夹具"]
    end

    Buffer --> OpsSDK
    Buffer --> Meta
    Buffer --> Color
    Buffer --> IO
    Buffer --> Thumb
    Buffer --> Ops
    Buffer --> Plugin

    OpsSDK --> DAG
    OpsSDK --> Ops
    OpsSDK --> Plugin
    OpsSDK --> IO

    Meta --> State
    Meta --> Thumb
    Meta --> IO

    DAG --> Tasks
    DAG --> State

    Ops --> Tasks

    State --> TUI
    IO --> TUI
    Tasks --> TUI
    Thumb --> TUI
    OpsSDK --> TUI
    Meta --> TUI
    Buffer --> TUI

    TestUtils -.-> Ops
    TestUtils -.-> DAG
```

### 引擎线程模型

后端引擎运行在异步线程池之上，采用三层线程分离策略：

```
主线程 (Main Thread)
├── 初始化引擎组件
├── 持有 RwLock<AppState>
└── 处理 Tauri 命令

Async Runtime (tokio multi-thread)
├── 文件 I/O 操作
├── 网络请求 (GPS geocode)
└── 事件推送

Compute Thread Pool (rayon)
├── DAG 节点并行求值
├── 算子像素处理
└── 缩略图生成
```

## 层间通信详解

### IPC 协议

前端与 Shell 之间通过 Tauri 2 的 IPC 机制通信。所有通信都是**序列化的 JSON**：

```mermaid
sequenceDiagram
    participant F as 前端 (WebView)
    participant S as Tauri Shell (Rust)
    participant B as 后端引擎

    Note over F,S: 命令调用 (invoke)
    F->>+S: invoke("read_file", { fileId })
    S->>B: AppStateHandle.registry.read(&path)
    B-->>S: Result<(SharedImage, MetaDataBag)>
    S-->>-F: Ok({ image, metadata })
    
    Note over F,S: 事件推送 (event emit)
    B->>S: BatchProgress { ... }
    S->>F: AppEvent::BatchProgress
    F->>F: useBatchStore 更新
```

### 数据序列化

层间传输的数据类型必须是 `Serialize + Deserialize`：

| 数据类型 | 序列化格式 | 传输方向 |
|---------|-----------|---------|
| `FileEntry` | JSON | Shell → 前端 |
| `SharedImage` | 引用计数指针，传递 ID | Shell → 前端 |
| `MetaDataBag` | JSON | Shell → 前端 |
| `Settings` | JSON | 双向 |
| `Preset` | JSON | 双向 |
| `BatchProgress` | JSON | Shell → 前端 |
| `AppEvent` | JSON (tagged enum) | Shell → 前端 |

### 安全边界

前端在 WebView 沙箱中运行，**没有直接的文件系统访问权限**。所有文件操作必须通过 Tauri 命令委托给 Shell。这提供了重要的安全保证：

- 前端无法读取用户文件系统上的任意文件
- 前端无法执行系统命令
- 插件代码运行在后端进程的沙箱中（通过 `libloading` 动态加载）
- 所有 I/O 操作经过 `imgcore-io` 的格式注册表验证

## 部署视图

```mermaid
flowchart TB
    subgraph Build["构建产物"]
        FE["frontend/dist/<br/>静态资源<br/>(JS/CSS/HTML)"]
        TUI["target/release/imgcore-tui<br/>原生可执行文件"]
    end

    subgraph Runtime["运行时代码"]
        WEBVIEW["Tauri WebView<br/>(系统原生 WebView)"]
        RUST["Rust 运行时<br/>(tokio + rayon)"]
        PLUGIN["插件 .so/.dll<br/>(动态加载)"]
    end

    subgraph Storage["存储"]
        FS["文件系统<br/>(照片目录)"]
        CONFIG["~/.config/imgcore/<br/>配置文件"]
        CACHE["~/.cache/imgcore/<br/>缩略图缓存"]
    end

    TUI -->|"启动"| WEBVIEW
    TUI -->|"嵌入"| RUST
    RUST -->|"libloading"| PLUGIN
    WEBVIEW -->|"加载"| FE
    RUST -->|"读写"| FS
    RUST -->|"读写"| CONFIG
    RUST -->|"读写"| CACHE
```

## 架构质量属性

### 可维护性

- 三者架构职责清晰，前端可以独立替换（例如改为 Electron 或原生 GTK）
- Shell 层仅 6 个源文件，保持极薄
- 后端 15 个 crate 按依赖分层，单方向依赖

### 性能

- 前端渲染与后端计算完全异步解耦
- DAG 调度器使用 rayon 实现节点级并行计算
- 缩略图 LRU 缓存避免重复解码
- 批处理调度器支持并发文件处理

### 可靠性

- AppStateHandle 使用 RwLock 实现读写分离
- 命令返回 Result，错误通过 String 序列化传递
- 事件系统保证单向推送，不会发生环回
- 日志系统（tracing）覆盖所有关键路径

### 安全性

- WebView 沙箱隔离前端
- 插件通过 libloading 动态加载，限定在插件进程空间
- 文件路径由 Shell 层校验，防止路径穿越
- 格式解码器通过 feature gate 条件编译，最小化攻击面

## 架构演进路线

```mermaid
timeline
    title imgcore 架构演进
    SP1 : 后端核心 crate 实现
         : DAG 引擎 + 算子 SDK
         : 插件加载器 + 测试工具
    SP2 : 格式 I/O + 色彩管理
         : EXIF/XMP 元数据解析
         : GPS 地理编码
    SP3 : Tauri 2 集成
         : 22 个命令实现
         : 事件系统 + 日志系统
    SP4 : 前端完整实现
         : 60 个组件 + 7 个 Store
         : E2E 测试 + CI/CD
    SP5+ : 插件生态
          : C2PA 签名
          : 云存储集成
```

---

*本文档与代码同步更新。如发现不一致，请提交 Issue 或 PR 至 [github.com/gmweinberg/PhotoPipeline](https://github.com/gmweinberg/PhotoPipeline)。*
