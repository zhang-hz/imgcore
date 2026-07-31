# 术语表

> 最后更新：2026-07-31
> 适用版本：0.1.0

本文档定义 imgcore 全站文档使用的标准术语。所有文档页必须引用本表。

## A-G 区块

- AlignedVec / Batch / BatchFullStatus / CSP / DAG / Develop / Event / EXIF / FileEntry / Group

### AlignedVec

行对齐的向量容器，用于存储 32 位浮点图像像素数据，每行末尾填充至对齐边界（默认 64 字节）。行对齐可显著提升 SIMD 与内存带宽效率，是 `ImageF32` 的底层像素存储结构，内部委托 `aligned-vec` crate 实现。

**相关主题**：[图像缓存 (Buffer)](/backend/buffer)、[数据流](/architecture/data-flow)

### Batch

批处理视图，imgcore 三种主要视图模式（Library / Develop / Batch）之一，用于对多张照片批量应用预设并执行处理。批处理支持队列管理、进度实时监控和日志查看。

**相关主题**：[批处理](/guide/batch-processing)、[Batch Components 设计](/frontend/2026-07-26-batch-components-design)

### BatchFullStatus

批处理完整状态数据结构，由 `batch_status` 命令返回，包含 batch_id、整体状态、逐项状态（`BatchItemStatus`）、总数与成功/失败计数、开始时间、已耗时和预计剩余时间（ETA）。前端 Batch Store 据此驱动进度条与状态面板。

**相关主题**：[API 参考 — batch 命令](/api/imgcore-api-reference#66-batch--批处理7-个命令)、[批处理](/guide/batch-processing)

### CSP

内容安全策略（Content Security Policy），Tauri 应用的 Web 安全策略，配置于 `tauri.conf.json` 的 `security.csp` 字段。CSP 限制前端页面可加载的资源来源与可执行的脚本，当前 imgcore 配置为 `null`（不限制），是后续安全加固的重点项。

**相关主题**：[Tauri 后端 (TUI)](/backend/tauri)、[总体架构](/architecture/)

### DAG

有向无环图（Directed Acyclic Graph），imgcore 编辑管线的核心数据结构。节点为算子（Operator），边定义处理顺序；无环性保证管线可确定性地拓扑排序执行。整个编辑会话、预设与批处理方案均以 DAG 为载体。

**相关主题**：[管线编辑](/guide/pipeline-editing)、[DAG 引擎 (Dag)](/backend/dag-engine)

### Develop

编辑视图，imgcore 三种主要视图模式（Library / Develop / Batch）之一，应用启动后的默认模式。在 Develop 视图中，用户通过 DAG 编辑器构建处理管线并在中央预览区实时查看效果。

**相关主题**：[界面导览](/guide/interface)、[DAG Editor 设计](/frontend/2026-07-26-dag-editor-design)

### Event

后端状态变更到前端 UI 更新的桥梁，通过 Tauri IPC 以发布-订阅模式传输。imgcore 定义 6 个 AppEvents 由后端 `emit` 发出（如缩略图就绪、批处理进度），前端通过 `listen` 订阅并更新对应 Store。

**相关主题**：[事件通信](/frontend/events)、[API 参考 — 事件参考](/api/imgcore-api-reference#5-事件参考)

### EXIF

可交换图像文件格式（Exchangeable Image File Format），嵌入在照片文件中的标准元数据。imgcore 通过 `imgcore-meta` 模块将 EXIF 解析为类型安全的结构，用于显示拍照参数、应用方向矫正及导出时保留版权信息。

**相关主题**：[元数据 (Meta/GPS)](/backend/meta)、[文件管理](/guide/file-management)

### FileEntry

文件库条目结构体，表示文件库中的一张照片，字段包括 id、路径、大小、修改时间及可选的评分、颜色标签和标签列表。所有文件列表操作（导入、缩略图、批处理队列）均以 `FileEntry` 为基本单位。

**相关主题**：[API 参考 — files 命令](/api/imgcore-api-reference#61-files--文件管理10-个命令)、[文件管理](/guide/file-management)

### Group

文件分组（FileGroup），将多张照片组织为命名集合，包含 id、名称、成员文件 id 集合、可选颜色和创建时间。分组用于按主题或拍摄批次管理照片，与评级、颜色标签同为文件库的组织手段。

**相关主题**：[API 参考 — groups 命令](/api/imgcore-api-reference#64-groups--文件分组7-个命令)、[文件管理](/guide/file-management)

## H-P 区块

- Histogram / ImageF32 / Library / Operator / Pipeline / Preset / Preview

### Histogram

直方图，显示图像亮度（及通道）分布的可视化组件。预览区提供迷你直方图（Mini Histogram）与直方图覆盖层（HistogramOverlay），调色时用于观察曝光与影调分布。

**相关主题**：[预览与对比](/guide/preview)、[Preview Canvas 设计](/frontend/2026-07-26-preview-canvas-design)

### ImageF32

32 位浮点像素图像数据结构，支持行对齐与多种色彩空间。内部使用 `AlignedVec<f32>` 存储像素，并携带完整元数据：尺寸、通道数、色彩空间、ICC profile、EXIF 方向、预乘 Alpha 状态及可选 GainMap HDR 元数据，是管线内图像数据的标准载体。

**相关主题**：[图像缓存 (Buffer)](/backend/buffer)、[数据流](/architecture/data-flow)

### Library

文件库视图，imgcore 三种主要视图模式（Library / Develop / Batch）之一，用于浏览、搜索、筛选和整理照片。文件库以 `FileEntry` 与 `Group` 为基础，配合缩略图 Filmstrip 呈现。

**相关主题**：[界面导览](/guide/interface)、[文件管理](/guide/file-management)

### Operator

算子，图像处理的最小功能单元（如曝光、白平衡、裁剪），实现 `Operator` trait 并由插件系统加载。算子注册时声明参数 Schema，主程序据此自动生成 UI 控件；`imgcore-ops-builtin` 提供内置算子集，`imgcore-ops-sdk` 供第三方开发自定义算子。

**相关主题**：[操作算子 (Ops)](/backend/ops)、[算子 SDK](/plugin/ops-sdk)

### Pipeline

编辑管线，由算子节点（DAG）连接而成的完整处理链。管线是照片编辑的载体：节点连接顺序即处理顺序，末端通常连接 File Output 节点完成输出；管线可整体保存为预设复用。

**相关主题**：[管线编辑](/guide/pipeline-editing)、[管线编辑器](/frontend/pipeline-editor)

### Preset

预设，包含完整 DAG 编辑方案的 JSON 文件，保存在 `~/.imgcore/presets/` 目录。预设可保存单张照片的编辑方案，也可在 Batch 视图中作为批处理方案应用到多张照片。

**相关主题**：[批处理](/guide/batch-processing)、[API 参考 — presets 命令](/api/imgcore-api-reference#65-presets--管线预设3-个命令)

### Preview

预览视图，imgcore 三种主要视图模式（Library / Develop / Batch）之一，中央预览区（PreviewCanvas）用于显示当前选中照片并支持缩放、平移与 Before/After 对比。参数调整时预览以智能防抖策略实时刷新。

**相关主题**：[预览与对比](/guide/preview)、[Preview Canvas 设计](/frontend/2026-07-26-preview-canvas-design)

## S-W 区块

- Schema / Store / Tauri / Thumbnail / Widget

### Schema

参数声明契约，算子在注册时以 JSON Schema（draft-07）声明其参数，`imgcore-schema` 模块将其转化为机器可读的 Schema 与 UI 可渲染的 Widget 描述。前端据此自动生成参数面板控件，使插件开发者无需修改主程序即可定义自定义 UI。

**相关主题**：[模式系统 (Schema)](/backend/schema)、[参数声明](/plugin/schema-definition)

### Store

前端状态管理单元，imgcore 前端基于 Zustand 定义 7 个 Store（App、Filmstrip、Plugin、Pipeline、Override、Batch、Settings），负责各模块的状态读写与跨 Store 通信，是前端与后端 IPC 数据的中转层。

**相关主题**：[状态管理](/frontend/stores)、[事件通信](/frontend/events)

### Tauri

Tauri 2 桌面应用框架，imgcore 的壳层：以系统 WebView 承载前端界面，通过 IPC `invoke` 命令与 Rust 后端通信。Tauri 还提供 capability 权限系统与 CSP 安全配置。

**相关主题**：[Tauri 后端 (TUI)](/backend/tauri)、[三层进程架构](/architecture/overview)

### Thumbnail

缩略图，照片的小尺寸预览图，由 `imgcore-thumb` 模块管理。系统采用多级 LRU 缓存、异步生成与智能失效策略，避免滚动文件列表时解码完整图像，确保 Filmstrip 流畅滚动。

**相关主题**：[缩略图引擎 (Thumb)](/backend/thumb)、[界面导览](/guide/interface)

### Widget

控件，参数面板中用于编辑参数的 UI 组件。`WidgetKind` 枚举定义 14 种控件类型（滑块、旋钮、下拉、色调曲线等），由后端 Schema 驱动渲染：无显式 widget 声明时按参数类型推断，复杂参数可显式指定。

**相关主题**：[控件体系](/frontend/widgets)、[模式系统 (Schema)](/backend/schema)
