# 依赖关系

> 本文档展示 imgcore 15 个 Rust crate 的完整依赖关系图，包括分层结构、层间依赖规则以及前后端跨语言依赖关系。

## Crate 总览

imgcore 后端由 15 个 Rust crate 组成，一起位于 `crates/` 目录下的 workspace 中。每个 crate 有明确的职责边界和接口面。

| 序号 | Crate | 职责 | 代码量 | 对外暴露 |
|------|-------|------|--------|---------|
| 1 | `imgcore-buffer` | 图像像素缓存、AlignedVec、ImageF32 | ~600 行 | ImageF32, SharedImage, ImageError |
| 2 | `imgcore-schema` | 参数 Schema 声明、JSON Schema 生成、校验 | ~400 行 | ParamSchema, WidgetKind, SchemaError |
| 3 | `imgcore-ops-sdk` | 算子开发 SDK：ImageOp trait、OpContext、MemIO | ~500 行 | ImageOp, OpContext, MemoryInput/Output, OpError |
| 4 | `imgcore-color` | 色彩空间表示、ICC profile 转换 (lcms2) | ~400 行 | ColorSpaceTag, ColorTransform |
| 5 | `imgcore-meta` | EXIF/XMP 元数据解析与存储 | ~350 行 | MetaDataBag, ExifData, MetaError |
| 6 | `imgcore-gps` | GPS 坐标解析、反向地理编码 | ~250 行 | GpsData, GeoLocation |
| 7 | `imgcore-dag` | DAG 图结构、调度器、节点缓存 (LRU) | ~800 行 | Graph, Scheduler, Node, DagCache, DagError |
| 8 | `imgcore-ops-builtin` | 10+ 内置图像算子 (Exposure/Crop/Levels 等) | ~1200 行 | BuiltinRegistry, BuiltinOp |
| 9 | `imgcore-plugin` | 插件动态加载 (libloading)、ABI 管理 | ~400 行 | PluginLoader, PluginOp, PluginError |
| 10 | `imgcore-io` | 文件格式编解码注册表、异步 I/O | ~700 行 | IoRegistry, Decoder/Encoder trait, IoError |
| 11 | `imgcore-state` | 应用状态、文件库、设置持久化 | ~500 行 | AppState, FileEntry, Settings, Preset |
| 12 | `imgcore-tasks` | 批处理任务调度、并发控制、进度报告 | ~600 行 | BatchScheduler, BatchTask, BatchProgress |
| 13 | `imgcore-thumb` | 缩略图生成与 LRU 缓存 | ~350 行 | ThumbnailGenerator, ThumbnailSize |
| 14 | `imgcore-test-utils` | 测试夹具、Mock 插件框架 | ~300 行 | MockPlugin, TestImage, Fixture |
| 15 | `imgcore-tui` | Tauri Shell 可执行体，包含命令、事件、状态包装 | ~600 行 | 56 个 Tauri 命令 (v2 API), AppEvent, AppStateWrapper |

## 分层依赖图

15 个 crate 分为 6 个层次，从底层基础设施到顶层 Tauri Shell：

```mermaid
flowchart TB
    subgraph L0["L0 基础设施层"]
        BUF["imgcore-buffer"]
        SCH["imgcore-schema"]
    end

    subgraph L1["L1 SDK 层"]
        SDK["imgcore-ops-sdk"]
    end

    subgraph L2["L2 核心层"]
        META["imgcore-meta"]
        COLOR["imgcore-color"]
        GPS["imgcore-gps"]
        OPS["imgcore-ops-builtin"]
        PLUGIN["imgcore-plugin"]
    end

    subgraph L3["L3 引擎层"]
        DAG["imgcore-dag"]
        IO["imgcore-io"]
    end

    subgraph L4["L4 应用层"]
        STATE["imgcore-state"]
        TASKS["imgcore-tasks"]
        THUMB["imgcore-thumb"]
    end

    subgraph L5["L5 Shell 层"]
        TUI["imgcore-tui"]
    end

    subgraph TEST["测试工具 (独立)"]
        TU["imgcore-test-utils"]
    end

    BUF --> SDK
    BUF --> META
    BUF --> COLOR
    BUF --> OPS
    BUF --> PLUGIN
    BUF --> IO
    BUF --> THUMB
    BUF --> TUI

    SCH --> OPS

    SDK --> DAG
    SDK --> OPS
    SDK --> PLUGIN
    SDK --> IO
    SDK --> TUI

    COLOR --> TUI

    META --> STATE
    META --> IO
    META --> THUMB
    META --> TUI

    GPS -.-> TUI

    DAG --> STATE
    DAG --> TASKS
    DAG --> TUI

    OPS --> TASKS

    IO --> TASKS
    IO --> TUI

    STATE --> TUI
    TASKS --> TUI
    THUMB --> TUI

    TU -.-> OPS
    TU -.-> DAG
    TU -.-> PLUGIN

    linkStyle 0,1,2,3,4,5,6,7 stroke:#666,stroke-width:1px
```

### 层定义与依赖规则

#### L0: 基础设施层

这两个 crate 是依赖树的最底层，不依赖任何其他 imgcore crate：

| Crate | 外部依赖 | 作用 |
|-------|---------|------|
| `imgcore-buffer` | `aligned-vec`, `serde`, `thiserror`, `tracing` | 像素数据结构，全局使用 |
| `imgcore-schema` | `serde_json`, `schemars`, `jsonschema`, `thiserror`, `tracing` | 参数模式系统，仅被 ops-builtin 使用 |

**规则**：L0 crate 不依赖任何其他 workspace crate，也不依赖任何图形/UI 库。

#### L1: 算子 SDK 层

| Crate | 依赖的 workspace crate | 外部依赖 |
|-------|----------------------|---------|
| `imgcore-ops-sdk` | `imgcore-buffer` | `rayon`, `serde`, `thiserror`, `tracing` |

**规则**：L1 仅依赖 L0，是算子开发的公共接口层。所有图像处理代码都通过此层与引擎交互。

#### L2: 核心层

这些 crate 实现图像处理的核心算法和领域逻辑：

| Crate | 依赖 | 说明 |
|-------|------|------|
| `imgcore-color` | `imgcore-buffer`, `lcms2` | 色彩管理，封装 Little CMS 2 |
| `imgcore-meta` | `imgcore-buffer`, `chrono` | 元数据容器，不直接解析文件（由 io 解析后装入） |
| `imgcore-gps` | `serde`, `reqwest`, `urlencoding` | GPS 解析，唯一有网络依赖的 crate |
| `imgcore-ops-builtin` | `imgcore-buffer`, `imgcore-ops-sdk`, `imgcore-schema` | 内置算子实现，最大的 crate |
| `imgcore-plugin` | `imgcore-buffer`, `imgcore-ops-sdk`, `libloading` | 动态插件加载，唯一使用 unsafe 的 crate |

**规则**：L2 crate 可以依赖 L0 和 L1，但 L2 crate 之间不存在相互依赖关系（ops-builtin 和 plugin 彼此独立）。

#### L3: 引擎层

这些 crate 组合下层能力构建引擎级别的服务：

| Crate | 依赖 | 说明 |
|-------|------|------|
| `imgcore-dag` | `imgcore-buffer`, `imgcore-ops-sdk`, `petgraph`, `rayon`, `lru` | 图引擎，依赖 petgraph 实现图算法 |
| `imgcore-io` | `imgcore-buffer`, `imgcore-meta`, `imgcore-ops-sdk`, `tokio`, 8 个可选的格式库 | 编解码引擎，通过 feature gate 选择格式支持 |

**规则**：L3 crate 可以依赖 L0/L1/L2，且 L3 crate 之间不存在相互依赖（dag 和 io 独立）。

#### L4: 应用层

这些 crate 面向应用场景，组合引擎层能力：

| Crate | 依赖 | 说明 |
|-------|------|------|
| `imgcore-state` | `imgcore-dag`, `imgcore-meta`, `tokio`, `uuid`, `chrono` | 应用状态持久化 |
| `imgcore-tasks` | `imgcore-buffer`, `imgcore-dag`, `imgcore-io`, `imgcore-state`, `imgcore-meta`, `imgcore-ops-sdk`, `tokio`, `rayon`, `parking_lot` | 批处理调度，最多的依赖 |
| `imgcore-thumb` | `imgcore-buffer`, `imgcore-meta`, `image`, `lru`, `parking_lot`, `uuid` | 缩略图引擎，使用 image crate 解码 |

**规则**：L4 crate 可以依赖 L0/L1/L2/L3，是应用逻辑的主要承载层。

#### L5: Shell 层

| Crate | 依赖 |
|-------|------|
| `imgcore-tui` | `imgcore-buffer`, `imgcore-io`, `imgcore-meta`, `imgcore-ops-sdk`, `imgcore-state`, `imgcore-tasks`, `imgcore-thumb`, `tauri 2`, `tokio`, `parking_lot`, `tracing-subscriber` |

**规则**：L5 是唯一可执行 crate（产生二进制），可以依赖任何其他 crate。它不暴露库接口（`#[cfg(feature = "tauri-backend")]` 下的模块对外有条件可见性）。

## 依赖关系明细

### 完整依赖矩阵

以下矩阵显示每个 crate 的工作空间内部依赖：

```
              buf sch sdk col met gps dag ops plg  io  sta tsk thu tui  tu
imgcore-buffer  -   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-schema  -   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-ops-sdk B   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-color   B   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-meta    B   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-gps     -   -   -   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-dag     B   -   S   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-ops-blt B   C   S   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-plugin  B   -   S   -   -   -   -   -   -   -   -   -   -   -   -
imgcore-io      B   -   S   -   M   -   -   -   -   -   -   -   -   -   -
imgcore-state   -   -   -   -   M   -   D   -   -   -   -   -   -   -   -
imgcore-tasks   B   -   S   -   M   -   D   O   -   I   -   -   -   -   -
imgcore-thumb   B   -   -   -   M   -   -   -   -   -   -   -   -   -   -
imgcore-tui     B   -   S   -   M   -   -   -   -   I   S   T   T   -   -
imgcore-test-ut B   -   S   -   -   -   -   -   P   -   -   -   -   -   -

图例: B=buffer, C=schema, S=ops-sdk, M=meta, D=dag, O=ops-builtin, I=io, P=plugin, T=tasks/thumb, -=无依赖
```

### 依赖传递性

由于依赖是传递的，每个 crate 的实际可见类型范围大于其直接依赖。但显式依赖必须列出，即使传递可用。

**关键传递路径**：

```
imgcore-tasks
├── imgcore-dag
│   ├── imgcore-ops-sdk
│   │   └── imgcore-buffer       ← 传递可见
│   └── imgcore-buffer           ← 直接依赖
├── imgcore-io
│   ├── imgcore-ops-sdk          ← 传递（但 tasks 已直接依赖）
│   ├── imgcore-meta             ← 传递
│   │   └── imgcore-buffer       ← 传递
│   └── imgcore-buffer           ← 直接依赖
├── imgcore-state
│   ├── imgcore-dag              ← 循环引用？不，state 依赖 dag，tasks 依赖 state
│   │   └── ...
│   └── imgcore-meta             ← 传递
├── imgcore-ops-sdk              ← 直接依赖
└── imgcore-buffer               ← 直接依赖
```

**无循环依赖**：整个依赖图被验证为无环图。Cargo 编译器保证没有循环依赖存在。

## 前端依赖关系

前端与后端通过 Tauri IPC 桥接，共享类型定义：

```mermaid
flowchart LR
    subgraph FrontendDeps["前端依赖树"]
        REACT["React 19<br/>@fluentui/react-components 9.56"]
        STATE["Zustand 5 + Immer 10"]
        FLOW["@xyflow/react 12"]
        VITE["Vite 5 + TypeScript 5.6"]
        TAURI["@tauri-apps/api 2.0<br/>@tauri-apps/plugin-dialog 2.0<br/>@tauri-apps/plugin-fs 2.0"]
        TEST["Vitest 4 + Playwright 1.62"]
    end

    subgraph BackendDeps["后端依赖"]
        RUST["Rust 工具链<br/>tokio + rayon + serde"]
        TUI_CRATE["imgcore-tui (Tauri 2)"]
    end

    subgraph SharedTypes["前后端共享类型"]
        COMMANDS["56 个 Tauri 命令签名 (v2 API)<br/>(invoke 类型安全)"]
        EVENTS["6 种 AppEvent<br/>(事件类型匹配)"]
    end

    TAURI -->|"invoke"| TUI_CRATE
    TAURI -->|"listen"| TUI_CRATE
    STATE --> TAURI
    FLOW --> STATE
    REACT --> FLOW
    VITE --> REACT
    TEST --> VITE

    COMMANDS -.->|"类型对应"| TUI_CRATE
    EVENTS -.->|"类型对应"| TUI_CRATE

    style FrontendDeps fill:#1a73e8,color:#fff
    style BackendDeps fill:#ea4335,color:#fff
    style SharedTypes fill:#34a853,color:#fff
```

### 前端内部依赖

前端 TypeScript 代码按功能组织，内部依赖如下：

```
src/
├── App.tsx                    ← 入口，组合所有模块
├── main.tsx                   ← ReactDOM.createRoot
├── types/                     ← 无依赖
│   ├── pipeline.ts
│   ├── operator.ts
│   ├── schema.ts
│   ├── image.ts
│   ├── batch.ts
│   ├── override.ts
│   ├── events.ts
│   └── settings.ts
├── stores/                    ← 依赖 types/
│   ├── useAppStore.ts
│   ├── usePipelineStore.ts
│   ├── useFilmstripStore.ts
│   ├── usePluginStore.ts
│   ├── useOverrideStore.ts
│   ├── useSettingsStore.ts
│   └── useBatchStore.ts
├── hooks/                     ← 依赖 stores/
│   ├── useKeyboard.ts
│   ├── useTauriCommand.ts
│   ├── useTauriEvent.ts
│   └── useContextMenu.ts
├── utils/                     ← 依赖 types/
│   ├── format.ts
│   ├── logger.ts
│   └── schemaToWidget.ts
├── components/                ← 依赖 stores/, hooks/, types/
│   ├── layout/                ← 框架组件
│   ├── filmstrip/             ← 缩略图面板
│   ├── pipeline/              ← DAG 编辑器
│   ├── preview/               ← 预览视图
│   ├── panel/                 ← 参数面板
│   ├── plugin-browser/        ← 插件浏览器
│   ├── batch/                 ← 批处理面板
│   ├── settings/              ← 设置对话框
│   ├── widgets/               ← 参数控件
│   └── common/                ← 通用组件
└── __tests__/                 ← 测试文件，依赖对应组件
```

## 依赖设计原则

### 1. 单向依赖

所有依赖箭头从上层指向上层，不存在下层依赖上层的反向依赖：

```
L5 Shell (imgcore-tui)
  ↑
L4 Application (state, tasks, thumb)
  ↑
L3 Engine (dag, io)
  ↑
L2 Core (color, meta, gps, ops-builtin, plugin)
  ↑
L1 SDK (ops-sdk)
  ↑
L0 Infrastructure (buffer, schema)
```

**例外**：`imgcore-test-utils` 被多个 crate 引用为 dev-dependency，但这是测试时的可选依赖，不影响发布构建。dev-dependency 不参与工作空间依赖图。

### 2. 接口面最小化

每个 crate 的 `lib.rs` 使用重导出控制 public API 面：

```rust
// imgcore-dag/src/lib.rs (示例)
pub use graph::Graph;
pub use scheduler::Scheduler;
pub use cache::NodeCache;
pub use error::DagError;

// 内部模块不公开
mod graph;
mod scheduler;
mod cache;
mod error;
mod topo_sort;  // 内部实现细节，不暴露
```

### 3. 特性门控 (Feature Gate)

`imgcore-io` 和 `imgcore-tui` 使用 Cargo features 实现条件编译：

```toml
# imgcore-io
[features]
default = ["std", "raw", "jxl", "avif", "heif", "meta"]
raw = ["dep:libraw-rs"]
jxl = ["dep:jpegxl-rs"]
avif = ["dep:ravif"]

# imgcore-tui
[features]
default = []
tauri-backend = ["dep:tauri"]
```

这允许在不需要时跳过重依赖的编译（如 libraw-rs 编译耗时较长）。

### 4. 共享工具依赖

工作空间级别的共享依赖统一在根 `Cargo.toml` 的 `[workspace.dependencies]` 中声明：

```toml
[workspace.dependencies]
thiserror = "1"
tracing = "0.1"
rayon = "1"
async-trait = "0.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
```

子 crate 通过 `version.workspace = true` 引用，保证版本一致性。

## 依赖度量

### 统计汇总

| 度量 | 值 |
|------|----|
| 总 crate 数 | 15 |
| 总外部依赖 | 37 个独立 crate |
| 最大编译耗时 | imgcore-io（8 个可选格式后端） |
| 最小编译耗时 | imgcore-schema（纯类型定义，无原生依赖） |
| 最重依赖库 | libraw-rs (RAW 解码)、lcms2 (色彩管理)、libheif-rs (HEIF) |

### 依赖深度

| Crate | 依赖深度 | 直接 workspace 依赖数 | 传递 workspace 依赖数 |
|-------|---------|---------------------|---------------------|
| imgcore-buffer | 0 | 0 | 0 |
| imgcore-schema | 0 | 0 | 0 |
| imgcore-ops-sdk | 1 | 1 | 1 |
| imgcore-color | 2 | 1 | 1 |
| imgcore-meta | 2 | 1 | 1 |
| imgcore-gps | 0 | 0 | 0 |
| imgcore-dag | 2 | 2 | 2 |
| imgcore-ops-builtin | 3 | 3 | 3 |
| imgcore-plugin | 2 | 2 | 2 |
| imgcore-io | 3 | 3 | 3 |
| imgcore-state | 3 | 2 | 4 |
| imgcore-tasks | 5 | 6 | 10 |
| imgcore-thumb | 3 | 2 | 2 |
| imgcore-tui | 6 | 7 | 14 |
| imgcore-test-utils | 2 | 2 | 2 |

### 编译影响

依赖深度最大的 crate 变更时会影响更多下游 crate：

```
imgcore-buffer 变更 → 影响 13 个下游 (86%)
imgcore-ops-sdk 变更 → 影响 8 个下游 (53%)
imgcore-meta 变更 → 影响 5 个下游 (33%)
imgcore-dag 变更 → 影响 3 个下游 (20%)
imgcore-tui 变更 → 影响 0 个下游 (0%，顶层的优势)
```

这是将 `imgcore-buffer` 放在最底层的设计理由：它的接口稳定度要求最高，一旦稳定应尽量避免破坏性变更。

---

*本文档与代码同步更新。完整的依赖信息请运行 `cargo tree` 查看。*
