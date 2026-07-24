# imgcore SP4: 前端设计规格书

- **日期**: 2026-07-24
- **范围**: 子项目 4 / 4 (`SP4`)
- **关联仓库**: PhotoPipeline
- **依赖**: SP1(核心 + DAG + 插件) + SP2(格式 I/O + 色彩/元数据) + SP3(Tauri 后端 + 批处理)已完成

> **本文档为前端设计规格书**,定义 Web 前端(React + TypeScript)的完整架构、组件规范、数据流和交互模式。实现时由代码填充。

---

## 目录

1. [第一部分: 架构概览](#第一部分-架构概览)
2. [第二部分: 项目结构](#第二部分-项目结构)
3. [第三部分: 设计系统](#第三部分-设计系统)
4. [第四部分: 控件库](#第四部分-控件库)
5. [第五部分: 按钮与指示器](#第五部分-按钮与指示器)
6. [第六部分: 布局与视图](#第六部分-布局与视图)
7. [第七部分: 四级覆盖系统 (Override)](#第七部分-四级覆盖系统-override)
8. [第八部分: 状态管理](#第八部分-状态管理)
9. [第九部分: 通信架构](#第九部分-通信架构)
10. [第十部分: 交互模式](#第十部分-交互模式)
11. [第十一部分: 数据流](#第十一部分-数据流)
12. [第十二部分: 开发阶段规划](#第十二部分-开发阶段规划)

---

## 第一部分: 架构概览

### 1.1 三层进程架构

SP4 前端运行在 Tauri 2 WebView 进程中,与后端 Rust 核心通过 Tauri IPC 通信。整体架构分为三层:

```
┌──────────────────────────────────────────────────────────────────────────┐
│  Layer 1: Web Frontend (React + TypeScript + Vite)                      │
│                                                                          │
│  ┌────────────┐  ┌──────────────┐  ┌────────────────┐  ┌─────────────┐  │
│  │  Zustand   │  │  ReactFlow   │  │  Component     │  │  Widget     │  │
│  │  Stores    │◄─│  DAG Editor  │  │  Library       │  │  Registry   │  │
│  │ (7 stores) │  │  (Pipeline)  │  │  (Views)       │  │  (14 kinds) │  │
│  └─────┬──────┘  └──────┬───────┘  └───────┬────────┘  └──────┬──────┘  │
│        │                │                  │                  │          │
│  ┌─────┴────────────────┴──────────────────┴──────────────────┴──────┐  │
│  │  Tauri IPC Bridge (invoke + event listeners)                      │  │
│  └──────────────────────────────────┬─────────────────────────────────┘  │
├─────────────────────────────────────┼───────────────────────────────────┤
│  Layer 2: Tauri 2 Desktop Shell     │  Process boundary                 │
│  (Rust, tauri.conf.json)            │  WebView ↔ Rust IPC               │
│                                     │  (serialized JSON over channel)    │
├─────────────────────────────────────┼───────────────────────────────────┤
│  Layer 3: Rust Backend (SP1 + SP2 + SP3)                                │
│                                                                          │
│  ┌────────────┐  ┌──────────────┐  ┌────────────┐  ┌───────────────┐    │
│  │  Commands  │  │  DAG Engine  │  │  Batch     │  │  App State    │    │
│  │  (22 cmd)  │◄─│  (Executor)  │  │  Scheduler │  │  Persistence  │    │
│  └────────────┘  └──────────────┘  └────────────┘  └───────────────┘    │
│  ┌────────────┐  ┌──────────────┐  ┌────────────┐  ┌───────────────┐    │
│  │  Registry  │  │  Thumbnail   │  │  Codecs    │  │  Plugin       │    │
│  │  (10 ops)  │  │  Generator   │  │  (I/O)     │  │  Loader       │    │
│  └────────────┘  └──────────────┘  └────────────┘  └───────────────┘    │
└──────────────────────────────────────────────────────────────────────────┘
```

### 1.2 层间依赖方向

| 方向 | 源层 | 目标层 | 机制 | 数据格式 |
|------|------|--------|------|----------|
| 命令调用 | Layer 1 (Frontend) | Layer 3 (Backend) | `window.__TAURI__.invoke()` | JSON (serde serialize/deserialize) |
| 事件推送 | Layer 3 (Backend) | Layer 1 (Frontend) | `event.emit()` / `listen()` | JSON with `kind` tag |
| 文件系统 | Layer 1 (Frontend) | Layer 2 (Tauri) | `@tauri-apps/plugin-fs` | Platform path |
| 窗口管理 | Layer 1 (Frontend) | Layer 2 (Tauri) | `@tauri-apps/api/window` | IPC |

依赖约束:
- Layer 1 永不直接访问文件系统或 GPU 计算 — 全部通过 Tauri IPC 委托给 Layer 3
- Layer 3 永不引用 Layer 1 的任何类型或组件 — 后端对前端零依赖
- Layer 2 仅作为轻量桥梁,不含业务逻辑

### 1.3 技术栈版本清单

| 类别 | 技术 | 版本要求 | 用途 |
|------|------|----------|------|
| 框架 | React | ^18.3.0 | UI 组件模型 |
| 语言 | TypeScript | ^5.4 | 类型安全 |
| 构建 | Vite | ^5.2 | 开发服务器 + 打包 |
| 桌面壳 | Tauri | ^2.0 | WebView 包装 + IPC |
| 状态管理 | Zustand | ^4.5 | 轻量级 Store |
| DAG 编辑器 | ReactFlow | ^11.10 | 管线节点编辑器 |
| Schema 校验 | AJV | ^8.16 | JSON Schema draft-07 验证 |
| 拖放 | dnd-kit | ^6.0 | 插件列表拖放 |
| 虚拟滚动 | react-window | ^1.8 | 缩略图虚拟列表 |
| 图标 | Phosphor Icons | ^2.0 | UI 图标系统 |
| 色彩处理 | culori | ^3.3 | 前端色彩空间转换 |
| 测试 (单元) | Vitest | ^1.6 | 组件测试 |
| 测试 (组件) | Testing Library | ^14 | React 组件测试 |
| CSS 方案 | CSS Modules | Vite 内置 | 样式隔离 |

### 1.4 关键架构决策

| 维度 | 决策 | 理由 |
|------|------|------|
| **前后端分离** | Web 前端 + Tauri 2 壳层 | 利用 Web 生态(ReactFlow / dnd-kit)加速开发;后端 Rust 无需处理 GUI 线程 |
| **Schema 驱动 UI** | JSON Schema draft-07 → 自动生成 ParameterPanel | 算子参数结构由后端 schema 文件定义,前端无需为每个算子写硬编码表单 |
| **状态管理** | Zustand 7 个独立 Store | 比 Redux 少 60% 样板代码;按视图拆分避免一个 Store 膨胀到数千行 |
| **DAG 渲染** | ReactFlow 自定义节点 + 边 | 内置拖放/连线/缩放/缩略图,社区成熟,避免自建图形引擎 |
| **控件注册** | WidgetKind 枚举 + 映射表 | 后端定义 14 种控件类型,前端 Registry 根据 `widget` 字段选择渲染器,可扩展 |
| **覆盖系统** | 四级覆盖层级 (Template → Group → Image → Manual) | 模仿 Lightroom 的覆盖机制,用户可批量调整后差异化微调 |
| **设计令牌** | CSS 自定义属性 + TypeScript 常量 | 避免硬编码颜色/间距,支持未来主题切换 |
| **IPC 批处理** | 命令调用 + 事件订阅 | 实时参数编辑触发 debounce 预览,批量处理通过事件推送进度 |

---

## 第二部分: 项目结构

### 2.1 完整目录树

```
imgcore/
├── frontend/                          # SP4 Web 前端 (React + TypeScript + Vite)
│   ├── index.html                     # Vite 入口 HTML
│   ├── vite.config.ts                 # Vite 配置 (proxy, alias, build)
│   ├── tsconfig.json                  # TypeScript 配置
│   ├── package.json                   # 依赖声明
│   ├── .eslintrc.cjs                  # ESLint 配置
│   ├── .prettierrc                    # Prettier 配置
│   ├── public/
│   │   └── favicon.svg                # 应用图标
│   ├── src/
│   │   ├── main.tsx                   # React 入口,挂载 App
│   │   ├── App.tsx                    # 根组件: 布局框架 + 路由
│   │   ├── App.module.css             # 全局布局样式
│   │   ├── vite-env.d.ts              # Vite 类型声明
│   │   │
│   │   ├── styles/                    # 设计系统
│   │   │   ├── tokens.css             # CSS 自定义属性 (颜色/间距/阴影/圆角)
│   │   │   ├── reset.css              # CSS Reset (box-sizing, margin)
│   │   │   ├── global.css             # 全局样式 (滚动条, 选中色)
│   │   │   ├── typography.ts          # 字体排版 TypeScript 常量
│   │   │   ├── colors.ts             # 颜色令牌 TypeScript 枚举
│   │   │   ├── spacing.ts            # 间距/尺寸 TypeScript 常量
│   │   │   └── shadows.ts            # 阴影/elevation TypeScript 常量
│   │   │
│   │   ├── types/                     # TypeScript 类型定义
│   │   │   ├── schema.ts             # JSON Schema 相关类型 (ParameterSchema, ParamType)
│   │   │   ├── widgets.ts            # WidgetKind 枚举 + WidgetProps
│   │   │   ├── commands.ts           # Tauri 命令参数/返回类型
│   │   │   ├── events.ts             # Tauri 事件负载类型
│   │   │   ├── dag.ts                # NodeId, Edge, NodeDescriptor, PersistedGraph
│   │   │   ├── preset.ts             # Preset, PresetMetadata
│   │   │   ├── library.ts            # FileEntry, FileGroup, FileLibrary
│   │   │   ├── settings.ts           # Settings, GpsProvider, RawEngine
│   │   │   ├── batch.ts              # BatchProgress, BatchState
│   │   │   ├── override.ts           # OverrideLevel, OverrideState
│   │   │   └── plugin.ts             # PluginManifest, LoadedPlugin
│   │   │
│   │   ├── hooks/                     # 自定义 Hooks
│   │   │   ├── useTauriCommand.ts    # invoke 封装 (loading/error/data)
│   │   │   ├── useTauriEvent.ts      # event listen 封装
│   │   │   ├── useDebounce.ts        # 通用 debounce
│   │   │   ├── useKeyboard.ts        # 全局键盘快捷键
│   │   │   ├── useContextMenu.ts     # 右键菜单状态管理
│   │   │   ├── useDragDrop.ts        # 拖放逻辑
│   │   │   └── usePipeline.ts        # DAG 编辑器业务逻辑
│   │   │
│   │   ├── stores/                    # Zustand 状态管理
│   │   │   ├── useAppStore.ts        # 应用全局状态 (activeView, theme, session)
│   │   │   ├── useFilmstripStore.ts  # 缩略图面板状态 (files, groups, selection)
│   │   │   ├── usePluginStore.ts     # 插件列表状态
│   │   │   ├── usePipelineStore.ts   # DAG 管线状态 (nodes, edges, selection)
│   │   │   ├── useOverrideStore.ts   # 四级覆盖状态
│   │   │   ├── useBatchStore.ts      # 批量处理状态
│   │   │   └── useSettingsStore.ts   # 设置状态
│   │   │
│   │   ├── components/                # 通用 UI 组件
│   │   │   ├── widgets/              # 控件库 (14 种 Widget)
│   │   │   │   ├── registry.ts       # WidgetKind → 组件映射表
│   │   │   │   ├── SliderWidget.tsx
│   │   │   │   ├── NumberWidget.tsx
│   │   │   │   ├── EnumWidget.tsx
│   │   │   │   ├── BoolWidget.tsx
│   │   │   │   ├── TextWidget.tsx
│   │   │   │   ├── FilePathInput.tsx
│   │   │   │   ├── ColorPicker.tsx
│   │   │   │   ├── CoordinateInput.tsx
│   │   │   │   ├── CurveWidget.tsx
│   │   │   │   ├── MaskHlsWidget.tsx
│   │   │   │   ├── LensfunWidget.tsx
│   │   │   │   ├── RectangleWidget.tsx
│   │   │   │   └── BrushWidget.tsx
│   │   │   │
│   │   │   ├── buttons/              # 按钮与指示器
│   │   │   │   ├── Button.tsx        # Primary / Subtle / Danger / Icon / Small / Warning
│   │   │   │   ├── StatusDot.tsx     # 状态指示点
│   │   │   │   ├── Badge.tsx         # 徽章
│   │   │   │   ├── OverrideDot.tsx   # 覆盖状态点 (⬜/🟡/🔵)
│   │   │   │   └── ProgressBar.tsx   # 进度条
│   │   │   │
│   │   │   ├── layout/               # 布局相关
│   │   │   │   ├── TitleBar.tsx      # 顶部标题栏 (44px)
│   │   │   │   ├── StatusBar.tsx     # 底部状态栏 (36px)
│   │   │   │   ├── Panel.tsx         # 可折叠面板容器
│   │   │   │   ├── SplitPane.tsx     # 可拖拽分割面板
│   │   │   │   ├── Toolbar.tsx       # 通用工具栏容器
│   │   │   │   ├── ContextMenu.tsx   # 右键菜单
│   │   │   │   └── Dialog.tsx        # 模态对话框
│   │   │   │
│   │   │   ├── filmstrip/            # 缩略图面板
│   │   │   │   ├── SidebarHeader.tsx # 侧栏头部 (标题 + 折叠)
│   │   │   │   ├── FilmstripToolbar.tsx
│   │   │   │   ├── SortBar.tsx       # 排序栏
│   │   │   │   ├── MultiSelectBar.tsx# 多选操作栏
│   │   │   │   ├── ImageList.tsx     # 虚拟滚动容器
│   │   │   │   ├── ImageCard.tsx     # 单张缩略图卡片
│   │   │   │   ├── FilterBar.tsx     # 筛选/搜索栏
│   │   │   │   ├── EmptyState.tsx    # 空状态提示
│   │   │   │   └── GroupTree.tsx     # 分组树
│   │   │   │
│   │   │   ├── plugin/               # 插件浏览器
│   │   │   │   ├── PluginBrowser.tsx # 插件浏览器容器
│   │   │   │   ├── PluginSearch.tsx  # 插件搜索
│   │   │   │   └── PluginCard.tsx    # 插件卡片 (可拖放)
│   │   │   │
│   │   │   ├── preview/              # 预览视图
│   │   │   │   ├── PreviewToolbar.tsx# 预览工具栏
│   │   │   │   ├── PreviewCanvas.tsx # 图像显示画布
│   │   │   │   └── InfoBar.tsx       # 图像信息栏
│   │   │   │
│   │   │   ├── pipeline/             # DAG 管线编辑器
│   │   │   │   ├── PipelineEditor.tsx# ReactFlow 容器
│   │   │   │   ├── DagNode.tsx       # 自定义节点渲染
│   │   │   │   ├── DagEdge.tsx       # 自定义边渲染
│   │   │   │   ├── PipelineToolbar.tsx
│   │   │   │   ├── PipelineStatus.tsx
│   │   │   │   └── MiniMap.tsx       # 缩略图
│   │   │   │
│   │   │   ├── params/               # 参数面板
│   │   │   │   ├── ContextBar.tsx    # 上下文栏 (Override 层级)
│   │   │   │   ├── PluginHeader.tsx  # 插件头部 (名称 + 启用)
│   │   │   │   ├── ControlPanel.tsx  # 参数面板容器
│   │   │   │   ├── ParamSection.tsx  # 参数分组区域
│   │   │   │   ├── ParamRow.tsx      # 单行参数 (标签 + 控件)
│   │   │   │   └── ExpressionEditor.tsx # 表达式编辑器
│   │   │   │
│   │   │   ├── batch/                # 批量处理
│   │   │   │   ├── BatchQueue.tsx    # 批量队列视图
│   │   │   │   ├── BatchQueueRow.tsx # 单行队列项 (4 状态)
│   │   │   │   ├── BatchProgress.tsx # 批处理进度概览
│   │   │   │   ├── BatchControls.tsx # 批处理控制按钮
│   │   │   │   └── BatchLog.tsx      # 批处理日志
│   │   │   │
│   │   │   └── settings/             # 设置对话框
│   │   │       ├── SettingsDialog.tsx# 设置对话框容器
│   │   │       ├── GeneralTab.tsx    # 通用设置
│   │   │       ├── BackendTab.tsx    # 后端设置
│   │   │       ├── OutputTab.tsx     # 输出设置
│   │   │       └── AdvancedTab.tsx   # 高级设置
│   │   │
│   │   ├── views/                     # 视图组装
│   │   │   ├── DevelopView.tsx       # 主编辑视图 (Filmstrip + Pipeline + Preview)
│   │   │   ├── LibraryView.tsx       # 图库视图
│   │   │   ├── BatchView.tsx         # 批处理视图
│   │   │   └── SettingsView.tsx      # 设置视图
│   │   │
│   │   └── utils/                    # 工具函数
│   │       ├── schema.ts             # JSON Schema 解析 (properties → ParamRow)
│   │       ├── debounce.ts           # debounce 工具函数
│   │       ├── throttle.ts           # throttle 工具函数
│   │       ├── color.ts              # 前端色彩转换
│   │       ├── format.ts             # 文件大小/日期格式化
│   │       └── id.ts                 # UUID 生成
│   │
│   └── __tests__/                    # 测试文件
│       ├── components/
│       │   └── widgets.test.tsx
│       ├── hooks/
│       │   └── useTauriCommand.test.ts
│       └── stores/
│           └── useAppStore.test.ts
│
├── src-tauri/                        # Tauri 2 壳层 (Rust, 已由 SP3 实现)
│   ├── src/
│   │   ├── commands.rs               # 22 个 invoke 命令
│   │   ├── events.rs                 # 6 个 AppEvent
│   │   ├── state.rs                  # AppStateHandle
│   │   ├── runtime.rs                # Tokio 运行时
│   │   └── lib.rs                    # 入口
│   ├── tauri.conf.json
│   └── capabilities/
│       └── default.json
│
└── crates/                           # Rust 核心库 (SP1/SP2/SP3 已完成)
    └── ... (14 个 crate)
```

### 2.2 文件职责说明

| 文件/目录 | 职责 | 对外接口 |
|-----------|------|----------|
| `main.tsx` | React 应用入口,挂载 `App` 到 DOM | 无 |
| `App.tsx` | 根组件: 布局框架(标题栏 + 主区域 + 状态栏),视图路由 | 无 |
| `tokens.css` | CSS 自定义属性定义全部设计令牌 | `var(--clr-*)`, `var(--sp-*)`, `var(--shadow-*)` |
| `types/schema.ts` | JSON Schema TypeScript 类型 | `ParameterSchema`, `ParameterType`, `WidgetHint` |
| `types/widgets.ts` | WidgetKind 枚举 + Widget Props | `WidgetKind`, `WidgetProps`, `WidgetRegistry` |
| `types/commands.ts` | Tauri 命令参数/返回类型 | `ListFilesParams`, `ListFilesResult` 等 |
| `types/events.ts` | Tauri 事件负载类型 | `BatchProgressPayload`, `PreviewUpdatedPayload` |
| `types/dag.ts` | DAG 数据类型 | `NodeId`, `Edge`, `PersistedGraph`, `OpDescriptor` |
| `types/override.ts` | 覆盖系统类型 | `OverrideLevel`, `OverrideState`, `ParamOverride` |
| `hooks/useTauriCommand.ts` | invoke 封装 Hook | `useTauriCommand<T>(cmd, args)` → `{data, loading, error}` |
| `hooks/useTauriEvent.ts` | event listen 封装 Hook | `useTauriEvent<T>(event, handler)` |
| `hooks/useKeyboard.ts` | 全局键盘快捷键 | `useKeyboard(key, handler)` |
| `hooks/useContextMenu.ts` | 右键菜单 | `useContextMenu()` → `{show, hide, pos}` |
| `stores/useAppStore.ts` | 应用全局状态 | `activeView`, `theme`, `session` |
| `stores/useFilmstripStore.ts` | 缩略图面板状态 | `files`, `groups`, `selectedIds`, `sortBy` |
| `stores/usePluginStore.ts` | 插件列表状态 | `plugins`, `searchQuery`, `categories` |
| `stores/usePipelineStore.ts` | DAG 管线状态 | `nodes`, `edges`, `selectedNodes`, `execState` |
| `stores/useOverrideStore.ts` | 四级覆盖状态 | `activeLevel`, `overrides`, `selectedLevel` |
| `stores/useBatchStore.ts` | 批量处理状态 | `queue`, `progress`, `logs` |
| `stores/useSettingsStore.ts` | 设置状态 | `settings` (全字段) |
| `components/widgets/registry.ts` | WidgetKind → React 组件映射 | `getWidget(kind): ComponentType` |
| `components/buttons/Button.tsx` | 多类型按钮组件 | `<Button variant="primary" size="sm" ...>` |
| `components/buttons/OverrideDot.tsx` | 覆盖状态点 | `<OverrideDot state="inherited" />` |
| `components/layout/TitleBar.tsx` | 顶部标题栏 | `<TitleBar title mode actions />` |
| `components/layout/StatusBar.tsx` | 底部状态栏 | `<StatusBar left right />` |
| `components/filmstrip/ImageCard.tsx` | 缩略图卡片 | `<ImageCard file thumbnail selected onSelect />` |
| `components/filmstrip/ImageList.tsx` | 虚拟滚动缩略图列表 | `<ImageList files itemSize />` |
| `components/plugin/PluginCard.tsx` | 可拖放插件卡片 | `<PluginCard plugin draggable />` |
| `components/preview/PreviewCanvas.tsx` | 图像显示组件 | `<PreviewCanvas imageId zoom pan />` |
| `components/pipeline/DagNode.tsx` | ReactFlow 自定义节点 | `<DagNode data={opDescriptor} />` |
| `components/pipeline/DagEdge.tsx` | ReactFlow 自定义边 | `<DagEdge data={edgeData} />` |
| `components/params/ContextBar.tsx` | 覆盖层级上下文栏 | `<ContextBar levels activeLevel onChange />` |
| `components/params/ParamRow.tsx` | 参数行 (标签 + Widget) | `<ParamRow schema value onChange />` |
| `components/params/ExpressionEditor.tsx` | 表达式编辑器 | `<ExpressionEditor value onChange />` |
| `components/batch/BatchQueueRow.tsx` | 批处理队列行 (4 状态) | `<BatchQueueRow file status progress />` |
| `components/settings/SettingsDialog.tsx` | 设置对话框 (4 tab) | `<SettingsDialog open onClose />` |
| `utils/schema.ts` | JSON Schema → 控件映射 | `schemaToParamRows(schema): ParamRowDef[]` |
| `views/DevelopView.tsx` | 主编辑视图组合 | `<DevelopView />` 组合 Filmstrip + Pipeline + Preview |

---

## 第三部分: 设计系统

### 3.1 颜色令牌系统

所有颜色定义在 `tokens.css` 中作为 CSS 自定义属性,同时在 `colors.ts` 中导出 TypeScript 常量供内联样式使用。系统采用深色主题(摄影软件惯例),未来可扩展浅色主题。

#### 背景色层叠

| 令牌 | 色值 Hex | 用途 | 组件映射 |
|------|----------|------|----------|
| `--clr-bg-base` | `#1a1a1a` | 最底层背景 | App 根容器 |
| `--clr-bg-surface` | `#222222` | 面板/卡片表面 | Filmstrip, PipelineEditor, ParameterPanel |
| `--clr-bg-elevated` | `#2a2a2a` | 升高表面(弹窗/菜单) | ContextMenu, Dialog, Dropdown |
| `--clr-bg-hover` | `#333333` | 悬停态背景 | Button hover, ListItem hover |
| `--clr-bg-active` | `#3a3a3a` | 激活/选中态背景 | Tab active, Selected item |
| `--clr-bg-input` | `#111111` | 输入框背景 | Slider track, NumberInput, TextInput |

#### 边框色

| 令牌 | 色值 Hex | 用途 | 组件映射 |
|------|----------|------|----------|
| `--clr-border-subtle` | `#333333` | 弱边框 | Panel 默认边框, Divider |
| `--clr-border-default` | `#444444` | 标准边框 | Input border, Card border |
| `--clr-border-strong` | `#555555` | 强调边框 | Table, Active tab underline |
| `--clr-border-focus` | `#4a9eff` | 聚焦态边框 (蓝色) | Input focus, Button focus ring |

#### 文字色

| 令牌 | 色值 Hex | 用途 | 组件映射 |
|------|----------|------|----------|
| `--clr-text-primary` | `#e0e0e0` | 主要文字 | Body text, Label |
| `--clr-text-secondary` | `#999999` | 次要文字 | Placeholder, Help text, Meta info |
| `--clr-text-disabled` | `#555555` | 禁用文字 | Disabled input, Inactive label |
| `--clr-text-inverse` | `#1a1a1a` | 反色文字 | Button primary text, Badge text |

#### 特殊色

| 令牌 | 色值 Hex | 用途 | 组件映射 |
|------|----------|------|----------|
| `--clr-accent` | `#4a9eff` | 主题色 (蓝色) | Primary Button, Active tab, Focus ring |
| `--clr-danger` | `#e74c3c` | 危险/错误色 | Danger Button, Error text, Badge error |
| `--clr-warning` | `#f39c12` | 警告色 | Warning Button, ProgressBar warning |
| `--clr-success` | `#27ae60` | 成功色 | StatusDot success, ProgressBar done |
| `--clr-override-inherit` | `#888888` | 继承覆盖 (灰色) | OverrideDot inherited state |
| `--clr-override-active` | `#f1c40f` | 激活覆盖 (黄色) | OverrideDot override state |
| `--clr-override-expression` | `#3498db` | 表达式覆盖 (蓝色) | OverrideDot expression state |
| `--clr-canvas-bg` | `#111111` | 预览画布背景 | PreviewCanvas |

### 3.2 字体排版

#### 字号 Scale

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--fs-xs` | 10px | 次要标注, Badge 文字 |
| `--fs-sm` | 11px | 状态栏, 辅助信息 |
| `--fs-base` | 12px | 正文/标签/控件文字 |
| `--fs-md` | 13px | 强调文字, 按钮文字 |
| `--fs-lg` | 14px | 面板标题, 节标题 |
| `--fs-xl` | 16px | 对话框标题, 视图标题 |
| `--fs-2xl` | 20px | 主标题 |

#### 字重映射

| 令牌 | 数值 | 用途 |
|------|------|------|
| `--fw-normal` | 400 | 正文, 标签 |
| `--fw-medium` | 500 | 按钮, 面板标题 |
| `--fw-semibold` | 600 | 对话框标题, 节标题 |
| `--fw-bold` | 700 | 强调文字 |

#### 行高

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--lh-tight` | 1.2 | 标题 |
| `--lh-normal` | 1.4 | 正文 |
| `--lh-loose` | 1.6 | 多行描述 |

#### 字体系列

```css
--font-sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
--font-mono: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
```

- UI 元素全部使用 `--font-sans`
- 表达式编辑器/数值输入使用 `--font-mono`

### 3.3 间距与尺寸

#### Spacing Scale

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--sp-1` | 2px | 微小间距 |
| `--sp-2` | 4px | 内边距微调 |
| `--sp-3` | 6px | 紧凑间距 |
| `--sp-4` | 8px | 标准间距 |
| `--sp-5` | 10px | 稍大间距 |
| `--sp-6` | 12px | 面板内边距 |
| `--sp-8` | 16px | 大间距 |
| `--sp-10` | 20px | 组件间距 |
| `--sp-12` | 24px | 节间距 |
| `--sp-16` | 32px | 面板间距 |
| `--sp-20` | 40px | 大面板间距 |

#### 面板标准尺寸

| 组件 | 尺寸 | 备注 |
|------|------|------|
| TitleBar | 高度 44px | 固定高度,不随内容滚动 |
| StatusBar | 高度 36px | 固定高度 |
| Filmstrip 宽度 | 240px | 可拖拽调整,最小 180px,最大 400px |
| ParameterPanel 宽度 | 280px | 可拖拽调整,最小 240px,最大 400px |
| PluginBrowser 宽度 | 260px | 可拖拽调整,最小 200px |
| PreviewCanvas 最小尺寸 | 320×240 | 低于此值显示缩放提示 |
| ImageCard | 60×60px | 缩略图卡片 |
| DAG Node 最小宽度 | 160px | 根据内容自适应扩展 |
| DAG Node 标题高度 | 28px | 含图标 + 名称 |
| Badge 尺寸 | 16×16px | 小圆形 |
| StatusDot 尺寸 | 8×8px | 小圆点 |
| OverrideDot 尺寸 | 12×12px | 中圆点 |

### 3.4 阴影与层级

#### Elevation Levels

| 令牌 | 阴影值 | 用途 |
|------|--------|------|
| `--shadow-none` | `none` | 无阴影 |
| `--shadow-sm` | `0 1px 2px rgba(0,0,0,0.3)` | 悬停态卡片 |
| `--shadow-md` | `0 2px 6px rgba(0,0,0,0.4)` | 下拉菜单, Tooltip |
| `--shadow-lg` | `0 4px 12px rgba(0,0,0,0.5)` | 对话框, 弹出面板 |
| `--shadow-xl` | `0 8px 24px rgba(0,0,0,0.6)` | 全屏覆盖, Modal backdrop |
| `--shadow-inner` | `inset 0 1px 3px rgba(0,0,0,0.4)` | 输入框内阴影 |

#### Z-Index 映射

| 层级 | z-index | 组件 |
|------|---------|------|
| 背景层 | 0 | App 根容器 |
| 面板层 | 10 | Filmstrip, Pipeline, Preview |
| 浮动层 | 20 | Tooltip, Dropdown |
| 覆盖层 | 30 | ContextMenu, Modal |
| 弹窗层 | 40 | Dialog, Toast |
| 拖拽层 | 50 | Drag overlay |
| 顶层 | 100 | Loading spinner overlay |

### 3.5 圆角与边框

#### Radius Scale

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--radius-sm` | 2px | Badge, StatusDot |
| `--radius-md` | 4px | Button, Input, Card |
| `--radius-lg` | 6px | Panel, Dialog |
| `--radius-xl` | 8px | Modal |
| `--radius-full` | 9999px | Pill/Switch |

#### Border-Width Scale

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--border-none` | 0 | 无边框 |
| `--border-thin` | 1px | 默认边框 |
| `--border-thick` | 2px | Focus ring, Active indicator |

### 3.6 过渡动画

#### Transition Tokens

| 令牌 | 值 | 用途 |
|------|-----|------|
| `--tr-fast` | `100ms ease-out` | 颜色/背景色变化 |
| `--tr-normal` | `150ms ease-out` | 展开/折叠, 滑入/滑出 |
| `--tr-slow` | `250ms ease-in-out` | 面板 resize, Dialog 打开 |
| `--tr-spring` | `300ms cubic-bezier(0.34, 1.56, 0.64, 1)` | 弹性动画 (按钮按下) |

默认缓动函数: `ease-out` 用于入场, `ease-in-out` 用于状态切换。

---

## 第四部分: 控件库

### 4.1 控件映射总表

前端 `WidgetRegistry` (位于 `components/widgets/registry.ts`) 将后端 JSON Schema 中的 `widget` 字段映射到具体 React 组件:

| ParameterType | WidgetKind | 组件 | 适用算子示例 |
|---------------|-----------|------|-------------|
| `number` (range) | `Slider` | `SliderWidget` | exposure.ev, levels.gamma, white_balance.tint |
| `number` (精确) | `Number` | `NumberWidget` | crop.x, crop.y, crop.width, crop.height |
| `string` (enum) | `Enum` | `EnumWidget` | output.format, color_space.from, color_space.to |
| `boolean` | `Bool` | `BoolWidget` | crop.flip_h, crop.flip_v |
| `string` (color) | `Color` | `ColorPicker` | (未来扩展的色彩参数) |
| `array` (2 元素) | `Point` | `CoordinateInput` | (未来扩展的坐标参数) |
| `object` (w/h) | `Size` | `CoordinateInput` | (未来扩展的尺寸参数) |
| `string` (path) | `Path` | `FilePathInput` | input.source, output.destination |
| `array` (curve) | `Curve` | `CurveWidget` | tone_curve.curve_r/c/g/b |
| `object` (HSL) | `MaskHls` | `MaskHlsWidget` | (HSL 蒙版参数) |
| `object` (lens) | `Lensfun` | `LensfunWidget` | (镜头校正参数) |
| `object` (rect) | `Rectangle` | `RectangleWidget` | (矩形裁剪参数) |
| `object` (brush) | `Brush` | `BrushWidget` | (笔刷参数) |
| (自定义) | `Custom` | `CustomWidget` | (插件自定义渲染器) |

映射逻辑位于 `registry.ts` 中的 `WIDGET_MAP`:

```typescript
// components/widgets/registry.ts
import { WidgetKind } from '../../types/widgets';

type WidgetComponent = React.ComponentType<WidgetProps>;

const WIDGET_MAP: Record<WidgetKind, WidgetComponent> = {
  [WidgetKind.Slider]:      SliderWidget,
  [WidgetKind.Number]:      NumberWidget,
  [WidgetKind.Enum]:        EnumWidget,
  [WidgetKind.Bool]:        BoolWidget,
  [WidgetKind.Color]:       ColorPicker,
  [WidgetKind.Point]:       CoordinateInput,
  [WidgetKind.Size]:        CoordinateInput,
  [WidgetKind.Path]:        FilePathInput,
  [WidgetKind.Curve]:       CurveWidget,
  [WidgetKind.MaskHls]:     MaskHlsWidget,
  [WidgetKind.Lensfun]:     LensfunWidget,
  [WidgetKind.Rectangle]:   RectangleWidget,
  [WidgetKind.Brush]:       BrushWidget,
};

export function getWidget(kind: WidgetKind): WidgetComponent {
  return WIDGET_MAP[kind];
}
```

### 4.2 SliderWidget 完整规格

**后端 schema 约定**: 参数 `type: "number"` 且包含 `minimum` + `maximum`(有界范围)。

```typescript
// types/widgets.ts
export interface SliderWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Slider;
  /** 当前值 */
  value: number;
  /** 最小值 */
  min: number;
  /** 最大值 */
  max: number;
  /** 步长 (默认 0.01) */
  step?: number;
  /** 默认值 (用于 reset) */
  defaultValue?: number;
  /** 小数点位数 (默认 2) */
  precision?: number;
  /** 是否对数刻度 (用于色温等感知非线性参数) */
  logarithmic?: boolean;
  /** 值变化回调 */
  onChange: (value: number) => void;
  /** 拖拽开始回调 (用于预览 debounce 策略切换) */
  onDragStart?: () => void;
  /** 拖拽结束回调 */
  onDragEnd?: () => void;
}
```

**视觉规格**:
- 高度: 20px (track 4px, thumb 14px)
- Track 颜色: `--clr-bg-input` 填充, 激活部分 `--clr-accent`
- Thumb: 圆形 14×14px, 颜色 `--clr-text-primary`, 悬停时 `--clr-accent`
- 数值显示在滑块右侧, 等宽字体 (`--font-mono`), 宽度 48px
- 悬停提示: 显示 `min` / `max` / `default` 值

**交互模式**:
| 操作 | 行为 |
|------|------|
| 拖拽 thumb | 实时更新值, 连续触发 onChange |
| 点击 track | 跳转点击位置 |
| Shift+拖拽 | 精细模式 (step × 0.1) |
| 双击 thumb | 重置为 defaultValue |
| 鼠标滚轮 (聚焦时) | 逐 step 增减 |
| 拖拽开始 | 调用 onDragStart → Store 切换到拖拽 debounce (50ms) |
| 拖拽结束 | 调用 onDragEnd → Store 切换到提交 debounce (300ms) |

### 4.3 NumberWidget 完整规格

**后端 schema 约定**: 参数 `type: "number"` 无范围约束或 `type: "integer"`。

```typescript
export interface NumberWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Number;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  defaultValue?: number;
  /** 是否为整数类型 */
  isInteger?: boolean;
  /** 单位后缀 (如 " px") */
  unit?: string;
  onChange: (value: number) => void;
}
```

**视觉规格**:
- 高度: 24px (与输入框一致)
- 背景: `--clr-bg-input`, 边框 `--clr-border-default`
- 字体: `--font-mono`, `--fs-base`
- 右侧上下箭头按钮 (Stepper), 宽度 16px
- 聚焦时显示全框蓝色边框 `--clr-border-focus`

**交互模式**:
| 操作 | 行为 |
|------|------|
| 直接输入 | 输入数字, Enter 确认或失焦确认 |
| 上下箭头点击 | 逐 step 增减 |
| 箭头长按 | 加速增减 (初始步长, 500ms 后 10 倍速) |
| 鼠标滚轮 (聚焦) | 逐 step 增减 |
| Esc | 取消编辑, 恢复此前值 |
| 非法输入 | 边框变红 `--clr-danger`, 不提交 |

### 4.4 EnumWidget (Dropdown) 完整规格

**后端 schema 约定**: 参数 `type: "string"` 且包含 `enum` 数组。

```typescript
export interface EnumWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Enum;
  value: string;
  /** 枚举值列表 (来自 schema.enum) */
  options: string[];
  /** 选项显示标签映射 (如无则直接显示 value) */
  labels?: Record<string, string>;
  onChange: (value: string) => void;
}
```

**视觉规格**:
- 高度: 24px
- 触发器: 输入框风格, 右侧箭头图标 `▼`
- 下拉面板: elevation `--shadow-md`, 最大高度 200px, 可滚动
- 选项样式: padding `--sp-4 --sp-6`, 悬停 `--clr-bg-hover`, 选中 `--clr-bg-active`
- 选中项标记: 左侧勾号图标

**交互模式**:
| 操作 | 行为 |
|------|------|
| 点击触发器 | 打开下拉面板 |
| 点击选项 | 选中并关闭面板 |
| 搜索输入 | 下拉打开时直接输入文字过滤选项 |
| 键盘 ↑/↓ | 导航选项 |
| Enter | 确认选中 |
| Esc | 关闭面板 |
| 点击外部 | 关闭面板 |

### 4.5 BoolWidget (Switch/Toggle) 完整规格

**后端 schema 约定**: 参数 `type: "boolean"`。

```typescript
export interface BoolWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Bool;
  value: boolean;
  /** 自定义标签 (默认 "Enabled") */
  label?: string;
  onChange: (value: boolean) => void;
}
```

**视觉规格**:
- 高度: 20px
- 宽度: 36px (Switch 轨道)
- Track: 宽度 36px, 高度 20px, 圆角 `--radius-full`
- Track 关闭色: `#555555`, 开启色: `--clr-accent`
- Thumb: 圆形 16×16px, 白色
- 标签显示在左侧, 点击标签同效果

**交互模式**:
| 操作 | 行为 |
|------|------|
| 点击 | 切换值 (带动画) |
| 空格 (聚焦时) | 切换值 |
| 递进/递退 | 无 (二值控件) |

### 4.6 TextWidget/StringInput 完整规格

**后端 schema 约定**: 参数 `type: "string"` 无 enum。

```typescript
export interface TextWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Enum; // 当 Enum 不可用时回退
  value: string;
  /** 占位符文本 */
  placeholder?: string;
  /** 是否多行 */
  multiline?: boolean;
  /** 最大长度 (0 = 无限制) */
  maxLength?: number;
  onChange: (value: string) => void;
}
```

**视觉规格**:
- 单行高度: 24px
- 多行: 最小高度 48px, 可拉伸
- 背景: `--clr-bg-input`, 边框 `--clr-border-default`
- 字体: `--font-sans`, `--fs-base`

**交互模式**: 标准文本输入行为, Enter 提交(单行), Ctrl+Enter 提交(多行)。

### 4.7 FilePathInput 完整规格

**后端 schema 约定**: 参数 `type: "string"` 且 `widget: "path"`。

```typescript
export interface FilePathInputProps extends WidgetBaseProps {
  kind: WidgetKind.Path;
  value: string;
  /** 文件选择器标题 */
  dialogTitle?: string;
  /** 文件过滤器 (如 "*.jpg;*.png") */
  filters?: string[];
  /** 是否为目录选择 (默认 false) */
  directory?: boolean;
  onChange: (value: string) => void;
}
```

**视觉规格**:
- 高度: 24px
- 左侧: 输入框显示路径文本
- 右侧: 文件夹图标按钮
- 当路径无效时, 文字显示为 `--clr-danger`

**交互模式**:
| 操作 | 行为 |
|------|------|
| 点击文件夹按钮 | 调用 Tauri `dialog.open()` 文件选择器 |
| 直接输入路径 | 手动键入路径, 失焦确认 |
| 拖放文件 | 从文件管理器拖放文件到输入框, 自动填充路径 |

### 4.8 ColorPicker 完整规格

**后端 schema 约定**: 参数 `widget: "color"`。

```typescript
export interface ColorPickerProps extends WidgetBaseProps {
  kind: WidgetKind.Color;
  value: [number, number, number]; // RGB 0..1
  /** 是否显示 Alpha 通道 */
  showAlpha?: boolean;
  onChange: (value: [number, number, number]) => void;
}
```

**视觉规格**:
- 触发器: 24×24px 色块, 当前颜色填充, 边框 `--clr-border-default`
- 下拉面板尺寸: 240×180px
- 色相条: 宽度 12px, 渐变彩虹
- 饱和度/明度面: 160×160px 方形
- Alpha 条: 仅在 showAlpha 时显示
- 当前颜色预览 + Hex 输入框在底部

**交互模式**:
| 操作 | 行为 |
|------|------|
| 点击色块 | 打开拾色器面板 |
| 点击/拖拽色相条 | 选择色相 |
| 点击/拖拽 SV 面 | 选择饱和度+明度 |
| 输入 Hex | 输入 #RRGGBB 实时更新 |
| 吸管 | (未来) 从预览图像取色 |

### 4.9 CoordinateInput 完整规格

支持 `Point` (2D 坐标) 和 `Size` (宽高) 两种变体。

```typescript
export interface CoordinateInputProps extends WidgetBaseProps {
  kind: WidgetKind.Point | WidgetKind.Size;
  /** [x, y] 或 [width, height] */
  value: [number, number];
  /** 坐标轴标签, 如 ["X", "Y"] 或 ["W", "H"] */
  labels: [string, string];
  min?: [number, number];
  max?: [number, number];
  step?: number;
  onChange: (value: [number, number]) => void;
}
```

**视觉规格**:
- 高度: 24px
- 两个等宽 NumberWidget 并排, 各带前缀标签
- 间距 `--sp-2`

### 4.10 CurveWidget (ToneCurve) 完整规格

**后端 schema 约定**: 参数 `type: "array"` 且 `widget: "curve"`。

```typescript
export interface CurveWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Curve;
  /** 控制点数组 [[x0,y0], [x1,y1], ...] */
  value: [number, number][];
  /** 通道标签, 如 "RGB", "R", "G", "B" */
  channel: string;
  /** 曲线颜色 (用于通道标识) */
  curveColor?: string;
  /** 是否可以添加/删除节点 */
  editable?: boolean;
  onChange: (value: [number, number][]) => void;
}
```

**视觉规格**:
- 画布尺寸: 180×180px (可缩放)
- 背景: 浅色网格 (4×4 分格), 网格线 `--clr-border-subtle`
- 对角线: 默认直线 `#666666`
- 控制点: 圆形 6×6px, 颜色按通道 (RGB=#fff, R=#ff4444, G=#44ff44, B=#4444ff)
- 曲线: 三次样条插值

**交互模式**:
| 操作 | 行为 |
|------|------|
| 点击曲线 | 在点击位置添加控制点 |
| 拖拽控制点 | 移动 (Y 限制 0-1, X 限制单调递增) |
| 删除控制点 | 右键点击 → "Delete" 或双击 |
| 重置 | 双击画布 → 恢复对角线 |
| 通道切换 | 选项卡式选择 RGB / R / G / B |
| 显示直方图 | 可选覆盖显示当前图像的通道直方图 |

### 4.11 WidgetKind 扩展枚举 (14 种自定义渲染器)

后端 `WidgetKind` 枚举定义 14 个变体, 前端 Registry 覆盖全部:

```typescript
// types/widgets.ts
export enum WidgetKind {
  Slider      = 'slider',
  Number      = 'number',
  Enum        = 'enum',
  Bool        = 'bool',
  Color       = 'color',
  Point       = 'point',
  Size        = 'size',
  Path        = 'path',
  Curve       = 'curve',
  MaskHls     = 'mask_hls',
  Lensfun     = 'lensfun',
  Rectangle   = 'rectangle',
  Brush       = 'brush',
}
```

**MaskHlsWidget**: HSL 蒙版编辑控件, 包含色相范围选择器(双滑块环形), 饱和度/明度范围滑块, 和柔和度滑块。

**LensfunWidget**: 镜头校正参数控件, 包含镜头型号选择器(数据库查询), 畸变校正量(滑块), 色差校正量(滑块), 暗角校正量(滑块)。

**RectangleWidget**: 矩形区域选择控件, 包含 X/Y 坐标(NumberWidget), 宽/高(NumberWidget), 和画布上可拖拽的矩形覆盖层。

**BrushWidget**: 笔刷参数控件, 包含笔刷大小(滑块), 硬度(滑块), 流量(滑块), 和画布上笔刷预览。

---

## 第五部分: 按钮与指示器

### 5.1 按钮类型完整规范

所有按钮使用统一 `<Button>` 组件, 通过 `variant` prop 切换类型。

```typescript
export interface ButtonProps {
  /** 按钮变体 */
  variant: 'primary' | 'subtle' | 'danger' | 'icon' | 'small' | 'warning';
  /** 按钮文字 / 子元素 */
  children: React.ReactNode;
  /** 禁用 */
  disabled?: boolean;
  /** 加载中 */
  loading?: boolean;
  /** 点击回调 */
  onClick?: () => void;
  /** 宽度撑满父容器 */
  fullWidth?: boolean;
  /** 图标 (icon variant 专用) */
  icon?: React.ReactNode;
  /** 工具提示 */
  title?: string;
}
```

#### Primary 按钮

| 属性 | 值 |
|------|-----|
| 背景 | `--clr-accent` (#4a9eff) |
| 文字 | `--clr-text-inverse` |
| 悬停 | 亮度提升 10% |
| 激活 | 亮度降低 10% |
| 禁用 | 透明度 0.4 |
| 高度 | 28px |
| 内边距 | `--sp-4 --sp-8` |
| 圆角 | `--radius-md` |
| 字体 | `--fw-medium`, `--fs-md` |
| 阴影 | `--shadow-sm` |

#### Subtle 按钮

| 属性 | 值 |
|------|-----|
| 背景 | 透明 |
| 文字 | `--clr-text-primary` |
| 悬停 | `--clr-bg-hover` |
| 激活 | `--clr-bg-active` |
| 高度 | 28px |
| 内边距 | `--sp-4 --sp-8` |

#### Danger 按钮

| 属性 | 值 |
|------|-----|
| 背景 | `--clr-danger` (#e74c3c) |
| 文字 | `#ffffff` |
| 悬停 | 亮度提升 10% |
| 激活 | 亮度降低 10% |
| 高度 | 28px |
| 圆角 | `--radius-md` |

#### Icon 按钮

| 属性 | 值 |
|------|-----|
| 尺寸 | 28×28px |
| 背景 | 透明 |
| 悬停 | `--clr-bg-hover` |
| 图标颜色 | `--clr-text-secondary` |
| 无文字内边距 | 0 (图标居中) |

#### Small 按钮

| 属性 | 值 |
|------|-----|
| 高度 | 20px |
| 内边距 | `--sp-2 --sp-4` |
| 字体 | `--fs-sm` |
| 圆角 | `--radius-sm` |
| 用于 | Badge, 内联操作 |

#### Warning 按钮

| 属性 | 值 |
|------|-----|
| 背景 | `--clr-warning` (#f39c12) |
| 文字 | `--clr-text-inverse` |
| 高度 | 28px |
| 圆角 | `--radius-md` |

### 5.2 按钮使用场景映射表

| 场景 | 按钮类型 | 示例 |
|------|---------|------|
| 主操作 | Primary | "应用预设", "导出", "开始批处理" |
| 次要操作 | Subtle | "取消", "关闭", "重置" |
| 危险操作 | Danger | "删除文件", "移除插件", "清除日志" |
| 工具栏操作 | Icon | "缩放", "平移", "全屏" |
| 内联操作 | Small | "添加标签", "编辑" |
| 注意操作 | Warning | "跳过", "覆盖确认" |

### 5.3 StatusDot 组件

```typescript
export interface StatusDotProps {
  /** 状态 */
  status: 'idle' | 'loading' | 'success' | 'error' | 'warning';
  /** 尺寸 (默认 sm) */
  size?: 'sm' | 'md';
}
```

**视觉规格**:
- `sm`: 8×8px, 圆角 `--radius-full`
- `md`: 12×12px, 圆角 `--radius-full`
- 颜色映射: idle=`--clr-text-disabled`, loading=`--clr-accent`(带旋转动画), success=`--clr-success`, error=`--clr-danger`, warning=`--clr-warning`
- loading 状态使用 CSS `@keyframes pulse` 呼吸动画

### 5.4 Badge 组件

```typescript
export interface BadgeProps {
  /** 计数或文字 */
  label: string | number;
  /** 变体 */
  variant?: 'default' | 'success' | 'warning' | 'error' | 'info';
  /** 尺寸 */
  size?: 'sm' | 'md';
}
```

**视觉规格**:
- `sm`: 高度 14px, 字体 `--fs-xs`, padding `--sp-1 --sp-2`
- `md`: 高度 18px, 字体 `--fs-sm`, padding `--sp-1 --sp-3`
- 圆角: `--radius-full`

### 5.5 OverrideDot 组件

```typescript
export interface OverrideDotProps {
  /** 覆盖状态 */
  state: 'inherited' | 'overridden' | 'expression';
  /** 尺寸 */
  size?: 'sm' | 'md';
  /** 点击回调 (用于打开覆盖菜单) */
  onClick?: () => void;
}
```

**视觉规格**:
| 状态 | 颜色 | 符号 | 说明 |
|------|------|------|------|
| `inherited` | `--clr-override-inherit` (#888888) | ⬜ 空心圆 | 继承上层值, 未手动覆盖 |
| `overridden` | `--clr-override-active` (#f1c40f) | 🟡 实心圆 | 当前层级已手动覆盖值 |
| `expression` | `--clr-override-expression` (#3498db) | 🔵 实心圆带 "f(x)" | 使用表达式计算值 |

- `sm`: 8×8px
- `md`: 12×12px
- 圆角: `--radius-full`
- 悬停时显示工具提示说明当前覆盖状态和源层级

### 5.6 进度条组件

```typescript
export interface ProgressBarProps {
  /** 进度 0-100 */
  value: number;
  /** 是否不确定进度 (动画闪烁) */
  indeterminate?: boolean;
  /** 变体 */
  variant?: 'default' | 'success' | 'warning' | 'error';
  /** 高度 (默认 4px) */
  height?: number;
  /** 是否显示百分比文字 */
  showLabel?: boolean;
}
```

**视觉规格**:
- 默认高度: 4px (thin), 8px (thick)
- 圆角: `--radius-full`
- Track 颜色: `--clr-bg-input`
- Fill 颜色: default=`--clr-accent`, success=`--clr-success`, warning=`--clr-warning`, error=`--clr-danger`
- indeterminate 时使用 CSS `@keyframes shimmer` 动画
- 百分比标签: 右侧, `--fs-sm`, `--clr-text-secondary`

---

## 第六部分: 布局与视图

### 6.1 TitleBar (44px, 带可拖拽区和 ModeSwitch)

#### 6.1.1 组件层级

```
<TitleBar>
├── <DraggableRegion>        # 整个 TitleBar 可拖拽 (Tauri window drag)
├── <AppIcon />              # 应用图标 20×20px, 左侧
├── <AppTitle />             # 应用名称 "imgcore", --fs-lg
├── <ModeSwitch />           # 视图模式切换 (Library / Develop / Batch)
│   ├── <ModeTab label="Library" />
│   ├── <ModeTab label="Develop" />
│   └── <ModeTab label="Batch" />
├── <Spacer />               # flex: 1
├── <PluginIndicator />      # 插件加载状态 StatusDot
├── <SettingsButton />       # Icon: gear
└── <WindowControls />       # Tauri window controls (min/max/close)
```

#### 6.1.2 子组件规格

```typescript
// TitleBar 主组件
interface TitleBarProps {
  activeMode: AppMode;
  onModeChange: (mode: AppMode) => void;
  pluginStatus: 'idle' | 'loading' | 'ready' | 'error';
  onOpenSettings: () => void;
}
```

**TitleBar 规格**:
- 高度: 44px (固定)
- 背景: `--clr-bg-base`
- 底部边框: 1px `--clr-border-subtle`
- 内边距: `0 --sp-4`
- display: flex, align-items: center

**ModeSwitch 规格**:
- 高度: 28px
- 背景: `--clr-bg-surface`
- 圆角: `--radius-md`
- Tab 内边距: `--sp-3 --sp-8`
- 激活 Tab: 背景 `--clr-accent`, 文字白色
- 悬停 Tab: 背景 `--clr-bg-hover`

**交互**:
| 操作 | 行为 |
|------|------|
| 点击 Mode Tab | 切换视图模式 |
| 在 DraggableRegion 拖拽 | 移动应用窗口 |
| 双击 DraggableRegion | 切换窗口最大化 |

#### 6.1.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| 正常 | 显示所有元素 |
| Empty (无插件) | PluginIndicator 隐藏 |
| PluginError | PluginIndicator 红色 StatusDot + tooltip |

#### 6.1.4 数据流

- `activeMode` 来自 `useAppStore.mode`
- `onModeChange` 写入 `useAppStore.setMode()`
- `pluginStatus` 来自 `usePluginStore.loadingStatus`

### 6.2 StatusBar (36px)

#### 6.2.1 组件层级

```
<StatusBar>
├── <LeftSection>
│   ├── <FileCount />          # "24 images selected"
│   ├── <Separator />          # | 分隔符
│   └── <ProcessingHint />     # "Processing..." / "Idle"
├── <CenterSection>
│   └── <MemoryUsage />        # "RAM: 1.2GB / 8GB"
├── <RightSection>
│   ├── <ZoomLevel />          # "66%"
│   ├── <ColorSpaceTag />      # "sRGB"
│   ├── <BitDepth />           # "32-bit float"
│   └── <ProgressIndicator />  # 批处理进度 (缩略)
└── <ResizeHandle />           # 右下角调整窗口大小
```

#### 6.2.2 子组件规格

```typescript
interface StatusBarProps {
  fileCount: { total: number; selected: number };
  processing: boolean;
  memoryMB: number;
  zoom: number;
  colorSpace: string;
  batchProgress?: { done: number; total: number };
}
```

**视觉规格**:
- 高度: 36px (固定)
- 背景: `--clr-bg-base`
- 顶部边框: 1px `--clr-border-subtle`
- 字体: `--fs-sm`, `--clr-text-secondary`
- display: flex, justify-content: space-between

### 6.3 Filmstrip (SidebarHeader, Toolbar, SortBar, MultiSelectBar, ImageList/ImageCard, FilterBar, EmptyState, GroupTree)

#### 6.3.1 组件层级

```
<Filmstrip>                          # 左侧面板, 默认宽度 240px
├── <SidebarHeader>                  # "Library" 标题 + 折叠按钮
├── <FilmstripToolbar>               # 工具栏: 导入/导出/新建组
├── <FilterBar>                      # 搜索/筛选 (文件类型, 日期, 评分)
├── <GroupTree>                      # 分组树 (拍摄日期/用户分组)
│   └── <GroupNode> (多个)           # 单个分组节点
├── <SortBar>                        # "Sort: Date ▲ | Name | Size"
├── <MultiSelectBar>                 # 多选时显示: "12 selected" + 操作按钮
├── <ImageList>                      # 虚拟滚动列表 (react-window)
│   └── <ImageCard> (多个)           # 缩略图卡片 60×60px
├── <EmptyState>                     # 无文件时提示 "Drop images here"
└── <FilmstripResizeHandle>          # 右侧拖拽调整宽度
```

#### 6.3.2 子组件规格

```typescript
// SidebarHeader
interface SidebarHeaderProps {
  title: string;
  collapsed: boolean;
  onToggleCollapse: () => void;
}

// FilmstripToolbar
interface FilmstripToolbarProps {
  onImport: () => void;
  onExport: () => void;
  onNewGroup: () => void;
  importing: boolean;
}

// ImageCard
interface ImageCardProps {
  file: FileEntry;
  thumbnail: string;       // data URL 或 blob URL
  selected: boolean;
  /** 选择顺序 (多选时 1-indexed) */
  selectionOrder?: number;
  onSelect: (id: Uuid, multi: boolean) => void;
  onContextMenu: (pos: { x: number; y: number }) => void;
  onDragStart: () => void;
}

// MultiSelectBar
interface MultiSelectBarProps {
  count: number;
  onBatchProcess: () => void;
  onRate: (stars: number) => void;
  onRemove: () => void;
  onGroup: () => void;
  onClearSelection: () => void;
}

// FilterBar
interface FilterBarProps {
  query: string;
  onQueryChange: (q: string) => void;
  fileTypeFilter: 'all' | 'raw' | 'jpeg' | 'other';
  onFileTypeFilterChange: (f: FileTypeFilter) => void;
}

// GroupTree
interface GroupTreeProps {
  groups: FileGroup[];
  activeGroupId: Uuid | null;
  onSelectGroup: (id: Uuid | null) => void;
  onContextMenu: (id: Uuid, pos: { x: number; y: number }) => void;
}

// EmptyState
interface EmptyStateProps {
  onImport: () => void;
}
```

**ImageCard 视觉规格**:
- 尺寸: 60×60px (固定)
- 间距: `--sp-2` (grid gap)
- 圆角: `--radius-sm`
- 默认: 显示缩略图, 底部文件名截断
- 选中: 2px `--clr-accent` 边框, 左上角选中序号 Badge
- 悬停: 背景 `--clr-bg-hover`, 右上角 Star 按钮
- 有覆盖: 左下角 OverrideDot
- 有错误: 右下角 StatusDot error

#### 6.3.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| Empty (无文件) | 显示 EmptyState, 拖放区域高亮 |
| Loading (加载缩略图) | ImageCard 显示灰色占位 + 脉冲动画 |
| Normal | 显示缩略图, 可选 |
| Error (缩略图生成失败) | ImageCard 显示破损图标 Overlay |
| MultiSelect | MultiSelectBar 滑入, 选中项 Border 增强 |

#### 6.3.4 数据流

```
用户操作 → useFilmstripStore
  ├── addFiles / removeFiles → invoke('add_files'/'remove_files')
  ├── selectFile → selectedIds updated
  ├── filterQuery → filteredFiles computed
  └── groupBy → groupTree computed

useFilmstripStore.selectedIds → MultiSelectBar (visible when >0)
useFilmstripStore.filteredFiles → ImageList (virtual scrolled)
useFilmstripStore.groups → GroupTree
```

### 6.4 PluginBrowser (PluginSearch, PluginCard, drag-and-drop)

#### 6.4.1 组件层级

```
<PluginBrowser>                      # 左侧面板, 位于 Filmstrip 下方或独立
├── <SidebarHeader>                  # "Plugins" 标题
├── <PluginSearch>                   # 搜索: "Search plugins..."
└── <PluginList>                     # 可滚动列表
    └── <PluginCard> (多个)          # 单个插件卡片 (可拖放)
```

#### 6.4.2 子组件规格

```typescript
interface PluginSearchProps {
  query: string;
  onQueryChange: (q: string) => void;
}

interface PluginCardProps {
  plugin: OpDescriptor;
  /** 是否已拖放到 DAG 中 (在图中高亮) */
  inUse: boolean;
  onDragStart: (plugin: OpDescriptor) => void;
}

interface PluginBrowserProps {
  plugins: OpDescriptor[];
  searchQuery: string;
  onSearchChange: (q: string) => void;
}
```

**PluginCard 视觉规格**:
- 高度: 36px
- 内边距: `--sp-3 --sp-6`
- 左侧: 类别图标 (按 OpCategory)
- 中间: 显示名称
- 右侧: 拖拽把手图标 (6 dots)
- 悬停: 背景 `--clr-bg-hover`
- 拖拽中: 透明度 0.5, 阴影 `--shadow-md`

#### 6.4.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| Empty (无插件) | "No plugins found" |
| Filtered (搜索无结果) | "No plugins match '{query}'" |
| Normal | 显示全部 10 个内置算子列表 |

#### 6.4.4 数据流

```
usePluginStore.plugins → OpDescriptor[] (来自后端)
  ├── 10 个内置算子: image.input, image.output, image.exposure, ...
  └── onDragStart → usePipelineStore: 暂存拖拽数据
```

### 6.5 PreviewView (PreviewToolbar, PreviewCanvas, InfoBar)

#### 6.5.1 组件层级

```
<PreviewView>                        # 中央预览区域
├── <PreviewToolbar>                 # 顶部工具栏
│   ├── <ZoomControls />             # 缩放: 33% | 50% | 66% | 100% | Fit | Fill
│   ├── <PanControls />              # 平移: 复位/适配
│   ├── <Splitter />                 # 分隔符
│   ├── <BeforeAfterToggle />        # 原图/处理后对比
│   ├── <OverlayControls />          # 叠加: 网格/裁剪框/直方图
│   └── <FullScreenButton />         # 全屏
├── <PreviewCanvas>                  # 图像显示
│   ├── <ImageLayer />               # 处理后图像
│   ├── <OriginalLayer />            # 原图 (对比模式)
│   ├── <GridOverlay />              # 三分网格/对角线
│   ├── <CropOverlay />              # 裁剪框
│   └── <HistogramOverlay />         # 直方图 (可选角落显示)
└── <InfoBar>                        # 底部信息栏
    ├── <Resolution />               # "6000×4000"
    ├── <FileSize />                 # "24.5 MB"
    ├── <ColorSpace />               # "sRGB"
    ├── <BitDepth />                 # "32-bit float"
    └── <Histogram />                # 迷你直方图
```

#### 6.5.2 子组件规格

```typescript
interface PreviewCanvasProps {
  /** 当前处理的图像 ID */
  imageId: Uuid | null;
  /** 缩放百分比 */
  zoom: number;
  /** 平移偏移 */
  pan: { x: number; y: number };
  /** 对比模式 */
  compareMode: 'off' | 'left-right' | 'top-bottom' | 'swipe';
  /** 叠加显示 */
  overlays: OverlayConfig;
  onZoomChange: (zoom: number) => void;
  onPanChange: (pan: { x: number; y: number }) => void;
}

interface PreviewToolbarProps {
  zoom: number;
  compareMode: CompareMode;
  overlays: OverlayConfig;
  onZoomChange: (zoom: number) => void;
  onFitToWindow: () => void;
  onFillWindow: () => void;
  onCompareModeChange: (mode: CompareMode) => void;
  onOverlaysChange: (cfg: OverlayConfig) => void;
  onFullScreen: () => void;
}

interface InfoBarProps {
  imageInfo: ImageInfo | null;
  histogram: HistogramData | null;
}
```

**PreviewCanvas 视觉规格**:
- 背景: `--clr-canvas-bg` (#111111)
- 图像: CSS `object-fit: contain`, 居中
- 缩放: 使用 CSS `transform: scale()` + `translate()`
- 对比模式: 使用 `clip-path` 分割或并排两个 canvas
- 网格: 1px `#ffffff` 透明度 0.15

#### 6.5.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| No Image | 显示 "Select an image to preview" 居中占位文字 |
| Loading | 脉冲动画占位 |
| Normal | 显示图像 + 工具栏 + 信息栏 |
| Error | 显示 "Failed to load image" + 重试按钮 |
| Processing | 左上角 StatusDot loading + "Processing..." |

#### 6.5.4 数据流

```
usePipelineStore.selectedNode → 当前预览的图像 ID
  ├── invoke('read_file', fileId) → SharedImage
  ├── 参数变化 → invoke('set_dag_param') → 后端处理 → event('preview_updated')
  └── PreviewCanvas 接收新的 image blob URL → 更新显示
```

### 6.6 PipelineEditor (ReactFlow, DagNode, DagEdge, Minimap, PipelineToolbar, PipelineStatus)

#### 6.6.1 组件层级

```
<PipelineEditor>                     # DAG 管线编辑区
├── <ReactFlow>                      # ReactFlow 容器
│   ├── <DagNode> (多个)             # 自定义节点
│   │   ├── <NodeHeader />           # 图标 + 名称 + EnableToggle
│   │   ├── <InputHandle />          # 左侧输入端口
│   │   ├── <OutputHandle />         # 右侧输出端口
│   │   └── <NodeStatus />           # StatusDot (dirty/ok/error)
│   ├── <DagEdge> (多个)             # 自定义边
│   ├── <MiniMap />                  # 缩略图导航 (左上角)
│   └── <Background />               # 点阵背景
├── <PipelineToolbar>                # 顶部浮动工具栏
│   ├── <UndoRedo />                 # 撤销/重做
│   ├── <AutoLayout />               # 自动布局
│   ├── <ExportPipeline />           # 导出 JSON
│   └── <ImportPipeline />           # 导入 JSON
└── <PipelineStatus>                 # 底部状态: "3 nodes, 2 edges | Exec: 45ms"
```

#### 6.6.2 子组件规格

```typescript
// DagNode (自定义 ReactFlow 节点)
interface DagNodeData {
  id: NodeId;               // u64
  opId: string;             // "image.exposure"
  displayName: string;      // "Exposure"
  category: OpCategory;     // "Input" | "Output" | "Filter" | ...
  icon: string;             // Phosphor icon name
  enabled: boolean;
  status: 'idle' | 'dirty' | 'computing' | 'ok' | 'error';
  /** 输入端口数 (默认 1) */
  inputs: number;
  /** 输出端口数 (默认 1) */
  outputs: number;
  onToggle: () => void;
}

// DagEdge 数据
interface DagEdgeData {
  srcPort: string;
  dstPort: string;
  /** 是否高亮 (选中或悬停) */
  highlighted: boolean;
}

interface PipelineToolbarProps {
  canUndo: boolean;
  canRedo: boolean;
  onUndo: () => void;
  onRedo: () => void;
  onAutoLayout: () => void;
  onExport: () => void;
  onImport: () => void;
}
```

**DagNode 视觉规格**:
- 最小宽度: 160px
- 标题高度: 28px
- 内边距: `--sp-2 --sp-4`
- 背景: `--clr-bg-surface`
- 边框: 1px `--clr-border-default`, 选中时 2px `--clr-accent`
- 圆角: `--radius-md`
- 阴影: `--shadow-sm`
- 标题: 左侧类别图标 (16×16px) + 显示名称 (`--fs-sm`, `--fw-medium`)
- 输入 Handle: 左侧圆形 8px, 颜色按端口类型
- 输出 Handle: 右侧圆形 8px
- EnableToggle: BoolWidget (小型)
- StatusDot: 右上角 8px

**DagEdge 视觉规格**:
- 颜色: `--clr-border-strong` (#555)
- 宽度: 2px
- 选中: `--clr-accent` (#4a9eff)
- 动画: 计算中时沿边流动的点动画 (CSS dash)

#### 6.6.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| Empty (无节点) | 显示 "Drag plugins here" 占位区 |
| Normal | 显示已有节点和连线 |
| Computing | 边显示流动动画, 节点 StatusDot spin |
| Error (节点失败) | StatusDot error, 节点边框红色 |
| Selecting | 多个节点选中 (框选), 节点边框 `--clr-accent` |

#### 6.6.4 数据流

```
usePipelineStore
  ├── nodes / edges → ReactFlow
  ├── onNodesChange → update node positions
  ├── onEdgesChange → update connections
  ├── onConnect → invoke('set_dag_param') → backend
  ├── selectNode → usePipelineStore.selectedNodeId → ParameterPanel 更新
  └── undo/redo → invoke('set_dag_param') + history stack
```

### 6.7 ParameterPanel (ContextBar, PluginHeader, ControlPanel, ParamSection, ParamRow, ExpressionEditor, AuxView)

#### 6.7.1 组件层级

```
<ParameterPanel>                     # 右侧参数面板
├── <ContextBar>                     # 覆盖层级上下文栏
│   ├── <LevelButton label="Template" />
│   ├── <LevelButton label="Group" />
│   ├── <LevelButton label="Image" />
│   └── <LevelButton label="Manual" />
├── <PluginHeader>                   # 选中插件信息
│   ├── <PluginIcon />               # 类别图标
│   ├── <PluginName />               # "Exposure"
│   ├── <PluginDescription />        # "Adjust exposure compensation"
│   └── <EnableToggle />             # BoolWidget (小型)
├── <ControlPanel>                   # 可滚动参数区
│   ├── <ParamSection> (多个)        # 参数分组
│   │   ├── <SectionHeader />        # 分组标题 + 折叠按钮
│   │   └── <ParamRow> (多个)        # 单行参数
│   │       ├── <ParamLabel />       # 标签 + OverrideDot
│   │       └── <Widget />           # 对应 Widget (Slider/Number/Enum/...)
└── <AuxView>                        # 辅助视图 (曲线/HSL/直方图)
    ├── <CurveWidget />              # 色调曲线
    └── <Histogram />                # 直方图
```

#### 6.7.2 子组件规格

```typescript
interface ContextBarProps {
  levels: OverrideLevel[];
  activeLevel: OverrideLevel;
  onLevelChange: (level: OverrideLevel) => void;
}

interface PluginHeaderProps {
  plugin: OpDescriptor | null;
  enabled: boolean;
  onToggle: (enabled: boolean) => void;
}

interface ControlPanelProps {
  /** JSON Schema properties → 参数行数组 */
  params: ParamRowDef[];
  /** 覆盖状态 */
  overrides: Record<string, OverrideState>;
  onParamChange: (key: string, value: unknown) => void;
}

interface ParamSectionProps {
  title: string;
  collapsed: boolean;
  onToggleCollapse: () => void;
  children: React.ReactNode;
}

interface ParamRowProps {
  /** 参数键名 */
  key: string;
  /** 参数定义 (来自 schema properties) */
  schema: ParameterSchema;
  /** 当前值 */
  value: unknown;
  /** 覆盖状态 */
  overrideState: OverrideState;
  /** 值变化回调 */
  onChange: (value: unknown) => void;
  /** 覆盖点击回调 */
  onOverrideClick: () => void;
}
```

**视觉规格**:
- 面板宽度: 280px (默认), 可拖拽调整
- 背景: `--clr-bg-surface`
- 左侧边框: 1px `--clr-border-subtle`
- ContextBar: 高度 32px, flex row, 4 个等宽按钮
- PluginHeader: min-height 48px, padding `--sp-6`
- ControlPanel: 可滚动 (overflow-y: auto)
- ParamSection title: 32px, border-bottom, collapsible
- ParamRow: 高度 24px + padding `--sp-1 0`, 标签和控件水平排列

#### 6.7.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| Empty (未选中节点) | 显示 "Select a node to edit" |
| Normal (选中节点) | 显示 PluginHeader + ControlPanel |
| ParamSection全部折叠 | 仅显示 section titles |
| OverrideActive | ParamRow 中 OverrideDot 显示黄色/蓝色 |
| MultiSelect (多节点选中) | ContextBar 显示 "3 nodes selected" |

#### 6.7.4 数据流

```
usePipelineStore.selectedNodeId → selected node descriptor
  ├── op.schema_json → schemaToParamRows() → ControlPanel
  ├── op.params → current values
  ├── param change → debounce 300ms → invoke('set_dag_param')
  └── useOverrideStore.overrides[paramKey] → OverrideDot

Schema → Widget 映射流程:
  schema.properties → 遍历每个 key
    ├── 检测 widget 字段 → WidgetKind
    ├── 检测 type/min/max/enum → 推断 WidgetKind (降级)
    └── 渲染对应 Widget 组件
```

### 6.8 BatchMode (BatchQueue, BatchQueueRow 4 states, BatchProgress, BatchControls, BatchLog)

#### 6.8.1 组件层级

```
<BatchMode>                          # 批处理视图
├── <BatchControls>                  # 控制栏
│   ├── <PresetSelector />           # 预设选择
│   ├── <OutputDirSelector />        # 输出目录选择
│   ├── <StartButton />              # Primary: "Start Batch"
│   ├── <CancelButton />             # Danger: "Cancel"
│   └── <ClearButton />              # Subtle: "Clear"
├── <BatchQueue>                     # 队列列表
│   └── <BatchQueueRow> (多个)       # 单行队列项
├── <BatchProgress>                  # 进度概览
│   ├── <OverallProgress />          # 总进度条
│   ├── <Stats />                    # "24/100 done, 2 failed"
│   └── <ElapsedTime />              # "00:02:34"
└── <BatchLog>                       # 日志面板
    └── <LogEntry> (多个)            # 单条日志: [file] [status] [timestamp]
```

#### 6.8.2 子组件规格

```typescript
interface BatchQueueRowProps {
  file: FileEntry;
  status: 'pending' | 'processing' | 'success' | 'error';
  progress?: number;          // 0-100
  errorMessage?: string;
  duration?: number;          // ms
  onRetry: () => void;
  onSkip: () => void;
}

interface BatchProgressProps {
  total: number;
  done: number;
  success: number;
  failed: number;
  startTime: number;          // timestamp
}

interface BatchControlsProps {
  selectedPresetId: Uuid | null;
  outputDir: string;
  onStart: () => void;
  onCancel: () => void;
  onClear: () => void;
  running: boolean;
}

interface BatchLogProps {
  entries: LogEntry[];
  onClear: () => void;
}
```

**BatchQueueRow 4 状态视觉规格**:
| 状态 | 背景 | 左侧标记 | 右侧 |
|------|------|---------|------|
| pending | `--clr-bg-surface` | StatusDot idle | 文件名 + 尺寸 |
| processing | `--clr-bg-surface` | StatusDot loading + spin | 文件名 + 进度条 |
| success | `--clr-bg-surface` | StatusDot success | 文件名 + 耗时 |
| error | 浅红背景 | StatusDot error | 文件名 + 错误信息 + Retry |

#### 6.8.3 状态覆盖矩阵

| 状态 | UI 表现 |
|------|---------|
| Empty (无文件) | "Add files to batch queue" |
| Ready (已选文件/预设) | StartButton 可用 |
| Running | StartButton 禁用, CancelButton 可用, ProgressBar 动态 |
| Completed | CancelButton 禁用, ClearButton 可用, stats 显示 |
| Error (部分失败) | 错误行红色, 显示 Retry 按钮 |

#### 6.8.4 数据流

```
useBatchStore
  ├── queue: files to process
  ├── progress: BatchProgress (from event 'batch_progress')
  ├── onStart → invoke('run_batch', {presetId, fileIds, outputDir})
  ├── onCancel → invoke('run_batch_cancel')
  └── event('batch_progress') → update progress

useFilmstripStore.selectedIds → batch queue (批量处理时)
```

### 6.9 SettingsDialog (4 tabs: General/Backend/Output/Advanced)

#### 6.9.1 组件层级

```
<SettingsDialog>                     # 模态对话框
├── <DialogHeader>                   # "Settings" + Close
├── <TabBar>                         # General | Backend | Output | Advanced
├── <TabContent>
│   ├── <GeneralTab>                 # 通用设置
│   │   ├── <DebounceSlider />       # Smart debounce: 100ms
│   │   ├── <ThumbnailCacheInput />  # 缩略图缓存: 100 MB
│   │   └── <GpsProviderSelect />    # GPS 提供商 (None/Gaode/Baidu/Google)
│   ├── <BackendTab>                 # 后端设置
│   │   ├── <RawEngineSelect />      # RAW 引擎 (LibRaw/LibrawRs)
│   │   ├── <WorkerThreads />        # 工作线程数 (NumberWidget)
│   │   └── <MemoryBudget />         # 内存预算 (MB)
│   ├── <OutputTab>                  # 输出设置
│   │   ├── <DefaultFormatSelect />  # 默认输出格式
│   │   ├── <DefaultOutputDir />     # 默认输出目录 (FilePathInput)
│   │   ├── <JxlEffort />            # JXL 编码 effort (1-9)
│   │   ├── <JxlDistance />          # JXL 编码 distance (0-15)
│   │   ├── <AvifQuality />          # AVIF 质量 (0-100)
│   │   └── <HeifQuality />          # HEIF 质量 (0-100)
│   └── <AdvancedTab>                # 高级设置
│       ├── <GpsApiKeys />           # GPS API 密钥管理
│       └── <PluginPath />           # 插件目录 (FilePathInput)
├── <DialogFooter>
│   ├── <ResetButton />              # Subtle: "Reset to Defaults"
│   ├── <CancelButton />             # Subtle: "Cancel"
│   └── <SaveButton />               # Primary: "Save"
</SettingsDialog>
```

#### 6.9.2 子组件规格

```typescript
interface SettingsDialogProps {
  open: boolean;
  onClose: () => void;
}

interface GeneralTabProps {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
}

interface BackendTabProps {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
}

interface OutputTabProps {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
}

interface AdvancedTabProps {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
}
```

**Settings 数据结构** (来自后端 Rust):

```typescript
interface Settings {
  gps_provider: GpsProvider;       // none | gaode | baidu | google
  gps_api_keys: Record<string, string>;
  smart_debounce_ms: number;       // default 100
  thumbnail_cache_mb: number;      // default 100
  raw_engine: RawEngine;           // libraw_rs | libraw
  default_output_format: string;   // default "jxl"
  default_output_dir: string | null;
  default_jxl_effort: number;      // 7
  default_jxl_distance: number;    // 1.0
  default_avif_quality: number;    // 90
  default_heif_quality: number;    // 90
}
```

#### 6.9.3 数据流

```
open → invoke('get_settings') → populate form
change → local state (not yet persisted)
Save → invoke('set_settings') → backend persist
Cancel → revert local state to saved values
Reset → invoke('set_settings', defaultSettings)
```

---

## 第七部分: 四级覆盖系统 (Override)

### 7.1 四级覆盖层级

覆盖系统允许用户在不同层级定义参数值,层级从上到下优先级递增:

```
Level 1: Template (模板)     ← 最底层, 预设定义的默认值
    ↓ 继承
Level 2: Group (分组)        ← 对整组图像生效
    ↓ 继承
Level 3: Image (单张图像)    ← 对单张图像的自定义值
    ↓ 继承
Level 4: Manual (手动)       ← 当前手动编辑 (最高优先级)
```

**覆盖规则**:
- 每个层级可为任意参数提供覆盖值
- 高优先级层级覆盖低优先级层级
- 只有当某层级显式设置了值时才被视为"覆盖",否则为"继承"
- 前端显示的值总是按优先级取最高级中显式设置的值
- 表达式覆盖允许用 JavaScript 表达式动态计算值

### 7.2 ContextBar 组件

ContextBar 位于 ParameterPanel 顶部, 显示 4 个层级按钮供用户切换当前编辑层级。

```typescript
interface LevelButton {
  level: OverrideLevel;
  label: string;
  /** 该层级是否有任何覆盖 */
  hasOverrides: boolean;
  active: boolean;
  onClick: () => void;
}

type OverrideLevel = 'template' | 'group' | 'image' | 'manual';

interface ContextBarProps {
  levels: OverrideLevel[];
  activeLevel: OverrideLevel;
  /** 各层级覆盖数量统计 */
  overrideCounts: Record<OverrideLevel, number>;
  onLevelChange: (level: OverrideLevel) => void;
}
```

**视觉规格**:
- 高度: 32px
- 背景: `--clr-bg-base`
- 沿顶部分布 4 个等宽按钮
- 激活按钮: 底部 2px `--clr-accent`, 文字 `--clr-accent`
- 有覆盖的按钮: 右侧显示 OverrideDot 小指示
- 按钮文字: "T" / "G" / "I" / "M" (缩写) 或全文

### 7.3 OverrideDot 组件 (3 状态)

已在第五部分 5.5 节详细定义。此处补充覆盖交互:

```typescript
// 覆盖菜单 (点击 OverrideDot 弹出)
interface OverrideMenuProps {
  currentState: OverrideState;
  onSetValue: () => void;       // 在当前层级设置值 (override)
  onResetToInherited: () => void; // 重置为继承
  onEditExpression: () => void;   // 编辑表达式
  /** 各级层的最终值 (只读显示) */
  inheritedValues: Record<OverrideLevel, unknown>;
}
```

### 7.4 参数行三种编辑模式

每个 ParamRow 根据 OverrideState 有三种编辑模式:

| 模式 | OverrideDot | Widget 交互 | 值来源 |
|------|-------------|-------------|--------|
| **Inherited** (继承) | ⬜ 灰色空心 | Widget 显示值但灰色/只读 | 来自上层级的最终值 |
| **Overridden** (覆盖) | 🟡 黄色实心 | Widget 完全可编辑 | 当前层级设定的值 |
| **Expression** (表达式) | 🔵 蓝色实心带 "f(x)" | 显示表达式输入框替代 Widget | JavaScript 表达式 |

```typescript
type ParamEditMode = 'inherited' | 'overridden' | 'expression';

interface ParamRowOverrideState {
  mode: ParamEditMode;
  /** 当前层级设定的值 (仅 overridden 模式有效) */
  value?: unknown;
  /** 表达式 (仅 expression 模式有效) */
  expression?: string;
  /** 继承来源说明 */
  inheritedFrom: OverrideLevel | null;
  /** 最终有效值 (经过继承链计算) */
  effectiveValue: unknown;
}
```

### 7.5 多选覆盖处理

当在 Filmstrip 中多选图像且在 ParameterPanel 中编辑参数时:

| 情况 | 行为 |
|------|------|
| 所有选中图像该参数值相同 | 正常显示值, 编辑同步到所有选中图像 |
| 值不同 | 显示 "--" 占位符, 编辑时设定新值到所有选中图像 |
| 部分图像有覆盖 | OverrideDot 显示半覆盖状态 (半黄半灰) |
| 批量重置 | 一键清除所有选中图像的该参数覆盖 |

```typescript
interface MultiSelectOverrideHandling {
  /** 是否为多选模式 */
  multiSelect: boolean;
  /** 参数值一致性: 'same' | 'mixed' | 'partially_overridden' */
  consistency: 'same' | 'mixed' | 'partially_overridden';
  /** 多选模式下设置值 → 应用到所有选中图像 */
  onBatchSet: (value: unknown) => void;
  /** 多选模式下清除覆盖 → 所有选中图像恢复继承 */
  onBatchReset: () => void;
}
```

---

## 第八部分: 状态管理

### 8.1 Zustand 架构设计 (7 stores overview)

```
┌─────────────────────────────────────────────────────────────────┐
│                         Zustand Stores                          │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────┐  跨 Store 通信通过 subscribe + setState       │
│  │ useAppStore  │  (无事件总线, 直接调用目标 store 的 action)   │
│  │ (全局/路由)   │                                              │
│  └──────┬───────┘                                               │
│         │ 订阅 activeMode                                       │
│  ┌──────┴───────────┐  ┌────────────────┐  ┌─────────────────┐  │
│  │ useFilmstripStore│  │ usePipelineSt. │  │ useOverrideStore│  │
│  │ (文件/缩略图/选)  │  │ (DAG 节点/边)   │  │ (覆盖层级)      │  │
│  └──────┬───────────┘  └───────┬────────┘  └────────┬────────┘  │
│         │                      │                     │           │
│         └──────────┬───────────┘                     │           │
│                    │ 文件选择→管线编辑                 │           │
│  ┌─────────────────┴──────────────┐  ┌───────────────┘           │
│  │        useBatchStore           │  │ 覆盖→参数面板             │
│  │        (批量队列/进度)          │  │                           │
│  └────────────────────────────────┘  │                           │
│  ┌───────────────────────────────────┘                           │
│  │  useSettingsStore                                             │
│  │  (应用设置)                                                   │
│  └───────────────────────────────────────────────────────────────┘
```

**设计原则**:
1. 每个 Store 负责一个独立领域, 不互相 import
2. 跨 Store 通信通过在 action 中调用其他 Store 的 `getState()`/`setState()`
3. 所有异步操作 (Tauri invoke) 在 action 中处理
4. Selector 函数保持最小化, 避免非必要重渲染
5. 使用 `shallow` 比较进行性能优化

### 8.2 useAppStore (full interface)

```typescript
interface AppState {
  // --- 模式 ---
  mode: 'library' | 'develop' | 'batch';
  
  // --- 会话 ---
  sessionId: string;
  startedAt: number;
  
  // --- 插件 ---
  pluginStatus: 'loading' | 'ready' | 'error';
  
  // --- UI 状态 ---
  title: string;
  theme: 'dark';
  
  // --- 对话框 ---
  settingsOpen: boolean;
  
  // --- Actions ---
  setMode: (mode: AppState['mode']) => void;
  setPluginStatus: (status: AppState['pluginStatus']) => void;
  openSettings: () => void;
  closeSettings: () => void;
  initializeSession: () => void;
}

// 初始状态
const initialAppState: AppState = {
  mode: 'develop',
  sessionId: crypto.randomUUID(),
  startedAt: Date.now(),
  pluginStatus: 'loading',
  title: 'imgcore',
  theme: 'dark',
  settingsOpen: false,
};
```

### 8.3 useFilmstripStore (full interface)

```typescript
interface FilmstripState {
  // --- 文件 ---
  files: FileEntry[];
  groups: FileGroup[];
  
  // --- 选择 ---
  selectedIds: Set<Uuid>;
  activeGroupId: Uuid | null;
  
  // --- 排序/筛选 ---
  sortBy: 'name' | 'date' | 'size';
  sortOrder: 'asc' | 'desc';
  filterQuery: string;
  fileTypeFilter: 'all' | 'raw' | 'jpeg' | 'other';
  
  // --- UI ---
  collapsed: boolean;
  importing: boolean;
  
  // --- Computed ---
  readonly filteredFiles: FileEntry[];       // 按 sort+filter 计算
  readonly selectedFiles: FileEntry[];       // 选中的文件列表
  readonly isMultiSelect: boolean;           // selectedIds.size > 1
  
  // --- Actions ---
  fetchFiles: () => Promise<void>;
  addFiles: (paths: string[]) => Promise<void>;
  removeFiles: (ids: Uuid[]) => Promise<void>;
  selectFile: (id: Uuid, multi: boolean) => void;
  selectAll: () => void;
  clearSelection: () => void;
  setSortBy: (by: FilmstripState['sortBy']) => void;
  setSortOrder: (order: FilmstripState['sortOrder']) => void;
  setFilterQuery: (q: string) => void;
  setFileTypeFilter: (f: FilmstripState['fileTypeFilter']) => void;
  toggleCollapsed: () => void;
  fetchGroups: () => Promise<void>;
  createGroup: (name: string, fileIds: Uuid[]) => Promise<void>;
  deleteGroup: (id: Uuid) => Promise<void>;
  setActiveGroup: (id: Uuid | null) => void;
}

// 后端 FileEntry 结构
interface FileEntry {
  id: string;       // UUID
  path: string;
  size: number;
  mtime: number;
}
```

### 8.4 usePluginStore (full interface)

```typescript
interface PluginState {
  // --- 插件列表 ---
  plugins: OpDescriptor[];
  
  // --- 搜索 ---
  searchQuery: string;
  
  // --- UI ---
  loadingStatus: 'loading' | 'ready' | 'error';
  
  // --- Computed ---
  readonly filteredPlugins: OpDescriptor[];
  readonly categories: OpCategory[];
  
  // --- Actions ---
  fetchPlugins: () => Promise<void>;
  setSearchQuery: (q: string) => void;
  /** 按类别过滤 */
  setCategoryFilter: (cat: OpCategory | null) => void;
}

// 后端 OpDescriptor 结构
interface OpDescriptor {
  id: string;              // "image.exposure"
  display_name: string;    // "Exposure"
  category: OpCategory;
  schema_json: object;     // JSON Schema draft-07
}

type OpCategory = 'Input' | 'Output' | 'Filter' | 'Transform' 
                | 'Geometry' | 'Color' | 'Metadata';
```

### 8.5 usePipelineStore (full interface)

```typescript
interface PipelineState {
  // --- DAG 状态 ---
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  
  // --- 选择 ---
  selectedNodeIds: string[];   // NodeId[]
  selectedEdgeIds: string[];
  
  // --- 执行 ---
  executionState: 'idle' | 'computing' | 'done' | 'error';
  executionTimeMs: number;
  
  // --- 撤销 ---
  canUndo: boolean;
  canRedo: boolean;
  
  // --- 拖放 (drag state) ---
  dragData: { pluginId: string } | null;
  
  // --- Computed ---
  readonly selectedNodes: PipelineNode[];
  readonly selectedNode: PipelineNode | null;   // 第一个选中的节点
  
  // --- Actions ---
  setNodes: (nodes: PipelineNode[]) => void;
  setEdges: (edges: PipelineEdge[]) => void;
  addNode: (opDescriptor: OpDescriptor, position: { x: number; y: number }) => void;
  removeNode: (id: string) => void;
  connectNodes: (src: string, srcPort: string, dst: string, dstPort: string) => void;
  disconnectNodes: (src: string, dst: string) => void;
  selectNodes: (ids: string[]) => void;
  selectEdges: (ids: string[]) => void;
  clearSelection: () => void;
  setExecutionState: (state: PipelineState['executionState']) => void;
  undo: () => void;
  redo: () => void;
  autoLayout: () => void;
  setDragData: (data: { pluginId: string } | null) => void;
  toggleNodeEnabled: (id: string) => void;
}

interface PipelineNode {
  id: string;
  type: string;              // 固定 "dagNode"
  position: { x: number; y: number };
  data: DagNodeData;
}

interface PipelineEdge {
  id: string;
  source: string;
  target: string;
  sourceHandle: string;
  targetHandle: string;
  type: string;              // 固定 "dagEdge"
  data: DagEdgeData;
}
```

### 8.6 useOverrideStore (full interface)

```typescript
interface OverrideState {
  // --- 层级 ---
  activeLevel: OverrideLevel;
  
  // --- 覆盖数据 ---
  // key: `${nodeId}:${paramKey}` → override value
  overrides: Record<string, {
    level: OverrideLevel;
    value: unknown;
    expression?: string;
  }>;
  
  // --- Actions ---
  setActiveLevel: (level: OverrideLevel) => void;
  setOverride: (nodeId: string, paramKey: string, value: unknown) => void;
  setExpression: (nodeId: string, paramKey: string, expr: string) => void;
  clearOverride: (nodeId: string, paramKey: string) => void;
  clearAllOverrides: (level?: OverrideLevel) => void;
  
  /** 获取指定层级和参数的有效值 (沿继承链上溯) */
  getEffectiveValue: (nodeId: string, paramKey: string) => unknown;
  
  /** 获取指定层级和参数的覆盖状态 */
  getOverrideState: (nodeId: string, paramKey: string) => {
    mode: ParamEditMode;
    effectiveValue: unknown;
    inheritedFrom: OverrideLevel | null;
  };
}
```

### 8.7 useBatchStore (full interface)

```typescript
interface BatchState {
  // --- 队列 ---
  queue: BatchQueueItem[];
  
  // --- 执行 ---
  running: boolean;
  currentBatchId: string | null;
  
  // --- 进度 ---
  progress: {
    done: number;
    total: number;
    success: number;
    failed: number;
  };
  
  // --- 日志 ---
  logs: LogEntry[];
  
  // --- 输出设置 ---
  outputDir: string;
  selectedPresetId: string | null;
  
  // --- Actions ---
  addToQueue: (files: FileEntry[]) => void;
  removeFromQueue: (fileId: string) => void;
  clearQueue: () => void;
  startBatch: () => Promise<void>;
  cancelBatch: () => Promise<void>;
  retryItem: (fileId: string) => Promise<void>;
  setOutputDir: (dir: string) => void;
  setSelectedPreset: (presetId: string) => void;
  updateProgress: (progress: BatchProgress) => void;
  addLog: (entry: LogEntry) => void;
  clearLogs: () => void;
}

interface BatchQueueItem {
  file: FileEntry;
  status: 'pending' | 'processing' | 'success' | 'error';
  progress: number;
  errorMessage?: string;
  durationMs?: number;
}

interface BatchProgress {
  batch_id: string;
  done: number;
  total: number;
  current_file: string | null;
  success: number;
  failed: number;
}
```

### 8.8 useSettingsStore (full interface)

```typescript
interface SettingsState {
  settings: Settings;
  loading: boolean;
  dirty: boolean;           // 是否有未保存更改
  
  // --- Actions ---
  fetchSettings: () => Promise<void>;
  updateSettings: (patch: Partial<Settings>) => void;
  saveSettings: () => Promise<void>;
  resetToDefaults: () => Promise<void>;
}
```

### 8.9 跨 Store 交互协议

| 触发场景 | 源 Store | 目标 Store | 交互方式 |
|----------|----------|-----------|----------|
| 文件选择 → DAG 编辑 | `useFilmstripStore.selectFile` | `usePipelineStore.loadGraph` | Action 中调用 `usePipelineStore.getState().loadGraph()` |
| DAG 节点选中 → 参数面板 | `usePipelineStore.selectNodes` | `useOverrideStore.setActiveLevel` | React 组件层 derive (useEffect) |
| 模式切换 → 视图切换 | `useAppStore.setMode` | 多个 Store 清理 | Action 中调用其他 Store 的 reset action |
| 参数编辑 → 覆盖记录 | `useOverrideStore.setOverride` | `usePipelineStore.markDirty` | Action 中调用 `usePipelineStore.getState().markDirty()` |
| 批处理完成 → 刷新缩略图 | `useBatchStore.startBatch` | `useFilmstripStore.fetchFiles` | batch complete event 触发 store action |
| 设置保存 → 重启提示 | `useSettingsStore.saveSettings` | `useAppStore` | 设置保存后设置 `settingsDirty: true` |

---

## 第九部分: 通信架构

### 9.1 Tauri Commands 完整定义表 (22 commands)

以下 22 个 Tauri invoke 命令在 `commands.rs` 中定义(有些是 stub 待实现)。

| # | 命令名 | 参数 | 返回 | 用途 | 实现状态 |
|---|--------|------|------|------|---------|
| C1 | `list_files` | 无 | `FileEntry[]` | 列出库中所有文件 | 已实现 |
| C2 | `add_files` | `paths: string[]` | `FileEntry[]` | 向库中添加文件 | 已实现 |
| C3 | `remove_files` | `file_ids: Uuid[]` | `void` | 从库中移除文件 | 已实现 |
| C4 | `read_file` | `file_id: Uuid` | `(SharedImage, MetaDataBag)` | 读取并解码文件 | 已实现 |
| C5 | `read_thumbnails` | `file_ids: Uuid[], size: 'tiny'|'small'|'medium'|'large'` | `SharedImage[]` | 批量读取缩略图 | 已实现 |
| C6 | `create_group` | `name: string, file_ids: Uuid[]` | `Uuid` | 创建新分组 | 已实现 |
| C7 | `list_groups` | 无 | `FileGroup[]` | 列出所有分组 | 已实现 |
| C8 | `delete_group` | `group_id: Uuid` | `void` | 删除分组 | 已实现 |
| C9 | `add_to_group` | `group_id: Uuid, file_ids: Uuid[]` | `void` | 添加文件到分组 | stub (返回错误) |
| C10 | `get_preset` | `preset_id: Uuid` | `Preset` | 获取预设 | 已实现 |
| C11 | `save_preset` | `preset: Preset` | `void` | 保存预设 | 已实现 |
| C12 | `list_presets` | 无 | `Preset[]` | 列出所有预设 | 已实现 |
| C13 | `set_dag_param` | `node_id: Uuid, params: Value` | `void` | 设置 DAG 节点参数 | 已实现 |
| C14 | `run_batch` | `preset_id: Uuid, file_ids: Uuid[], output_dir: string` | `Uuid` (batch_id) | 启动批处理 | 已实现 |
| C15 | `run_batch_cancel` | `batch_id: Uuid` | `void` | 取消批处理 | 已实现 |
| C16 | `get_batch_state` | `batch_id: Uuid` | `string` | 查询批处理状态 | stub (返回错误) |
| C17 | `get_dag_state` | `batch_id: Uuid` | `string` | 查询 DAG 状态 | stub (返回错误) |
| C18 | `get_error_log` | `batch_id: Uuid` | `string` | 获取错误日志 | stub (返回错误) |
| C19 | `get_settings` | 无 | `Settings` | 获取应用设置 | 已实现 |
| C20 | `set_settings` | `value: Settings` | `void` | 设置应用设置 | 已实现 |
| C21 | `geocode_query` | `query: string` | `string` | 地理编码查询 | stub (返回错误) |
| C22 | `geocode_search` | `address: string` | `string` | 地理编码搜索 | stub (返回错误) |

**前端调用封装** (`hooks/useTauriCommand.ts`):

```typescript
interface UseTauriCommandResult<T> {
  data: T | null;
  loading: boolean;
  error: string | null;
  execute: (...args: unknown[]) => Promise<T>;
}

function useTauriCommand<T>(
  cmd: string, 
  args?: Record<string, unknown>,
  options?: { immediate?: boolean }
): UseTauriCommandResult<T>;
```

### 9.2 Tauri Events 完整定义表 (6 events with payload/purpose)

以下 6 个事件在 `events.rs` 的 `AppEvent` 枚举中定义:

| # | 事件名 (kind) | Payload | 用途 | 触发条件 |
|---|---------------|---------|------|---------|
| E1 | `batch_progress` | `{ batch_id, done, total, current_file, success, failed }` | 推送批处理进度 | BatchScheduler 每完成一个文件 |
| E2 | `preview_updated` | `{ node_id, image_id, status }` | 通知前端预览图像已更新 | DAG 参数变化后重新计算完成 |
| E3 | `thumbnail_ready` | `{ file_id, size, image_id }` | 通知缩略图生成完成 | 后台缩略图生成完成 |
| E4 | `log_error` | `{ file_id: Option<Uuid>, error: string }` | 推送错误日志 | 批处理/文件操作出错 |
| E5 | `state_changed` | `{ state_kind: string }` | 通知应用状态已变化 | 后端状态持久化完成 |
| E6 | `settings_changed` | 无有效载荷 | 通知设置已更新 | 设置保存完成 |

**前端监听封装** (`hooks/useTauriEvent.ts`):

```typescript
function useTauriEvent<T>(
  event: string,
  handler: (payload: T) => void,
  deps?: unknown[]
): void;

// 使用示例:
useTauriEvent<BatchProgress>('batch_progress', (payload) => {
  useBatchStore.getState().updateProgress(payload);
});
```

### 9.3 前端 Hooks 封装

#### useTauriCommand

```typescript
// hooks/useTauriCommand.ts
import { invoke } from '@tauri-apps/api/core';
import { useState, useCallback, useEffect } from 'react';

export function useTauriCommand<T>(
  cmd: string,
  args?: Record<string, unknown>,
  options?: { immediate?: boolean }
) {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const execute = useCallback(async (...executeArgs: unknown[]) => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<T>(cmd, executeArgs.length > 0 ? executeArgs[0] as Record<string, unknown> : args);
      setData(result);
      return result;
    } catch (e) {
      const msg = typeof e === 'string' ? e : String(e);
      setError(msg);
      throw e;
    } finally {
      setLoading(false);
    }
  }, [cmd, args]);

  useEffect(() => {
    if (options?.immediate) {
      execute();
    }
  }, [options?.immediate]);

  return { data, loading, error, execute };
}
```

#### useTauriEvent

```typescript
// hooks/useTauriEvent.ts
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { useEffect, useRef } from 'react';

export function useTauriEvent<T>(
  event: string,
  handler: (payload: T) => void,
  deps: unknown[] = []
) {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let unlisten: UnlistenFn;
    (async () => {
      unlisten = await listen<T>(event, (e) => {
        handlerRef.current(e.payload);
      });
    })();
    return () => { unlisten?.(); };
  }, [event, ...deps]);
}
```

#### useKeyboard

```typescript
// hooks/useKeyboard.ts
type KeyCombo = string;  // "Ctrl+Z", "Shift+A", "Delete"

export function useKeyboard(
  combo: KeyCombo,
  handler: (e: KeyboardEvent) => void,
  options?: { enabled?: boolean }
) {
  useEffect(() => {
    if (options?.enabled === false) return;
    
    const listener = (e: KeyboardEvent) => {
      const parts = combo.split('+');
      const key = parts.pop()!.toLowerCase();
      const ctrl = parts.includes('Ctrl') || parts.includes('Control');
      const shift = parts.includes('Shift');
      const alt = parts.includes('Alt');
      
      if (
        e.key.toLowerCase() === key &&
        e.ctrlKey === ctrl &&
        e.shiftKey === shift &&
        e.altKey === alt
      ) {
        e.preventDefault();
        handler(e);
      }
    };
    
    window.addEventListener('keydown', listener);
    return () => window.removeEventListener('keydown', listener);
  }, [combo, handler, options?.enabled]);
}
```

#### useContextMenu

```typescript
// hooks/useContextMenu.ts
interface ContextMenuState {
  show: boolean;
  x: number;
  y: number;
  data?: unknown;
}

export function useContextMenu() {
  const [state, setState] = useState<ContextMenuState>({
    show: false, x: 0, y: 0
  });
  
  const show = useCallback((x: number, y: number, data?: unknown) => {
    setState({ show: true, x, y, data });
  }, []);
  
  const hide = useCallback(() => {
    setState(prev => ({ ...prev, show: false }));
  }, []);
  
  // 点击外部关闭
  useEffect(() => {
    if (!state.show) return;
    const close = () => hide();
    window.addEventListener('click', close);
    return () => window.removeEventListener('click', close);
  }, [state.show, hide]);
  
  return { ...state, show, hide };
}
```

---

## 第十部分: 交互模式

### 10.1 全局键盘快捷键表

| 快捷键 | 作用域 | 行为 |
|--------|--------|------|
| `Ctrl+Z` | 全局 | 撤销上次操作 |
| `Ctrl+Shift+Z` | 全局 | 重做上次撤销 |
| `Ctrl+S` | 全局 | 保存当前管线预设 |
| `Ctrl+O` | 全局 | 打开文件 (触发文件选择器) |
| `Ctrl+A` | Filmstrip | 全选所有文件 |
| `Ctrl+I` | 全局 | 导入文件 |
| `Ctrl+E` | 全局 | 导出 (批处理) |
| `Delete` / `Backspace` | Pipeline | 删除选中节点/边 |
| `Ctrl+D` | Pipeline | 复制选中节点 |
| `Space` | 全局 | 切换播放/暂停 (批处理) |
| `F` | Preview | 适配窗口 (Fit to Window) |
| `Z` | Preview | 100% 缩放 |
| `Ctrl+0` | 全局 | 重置缩放 |
| `Ctrl+1` | 全局 | 切换到 Library 视图 |
| `Ctrl+2` | 全局 | 切换到 Develop 视图 |
| `Ctrl+3` | 全局 | 切换到 Batch 视图 |
| `Ctrl+,` | 全局 | 打开设置 |
| `Escape` | 全局 | 关闭当前弹出/取消选择 |
| `?` | 全局 | 显示快捷键帮助 |
| `Tab` | Pipeline | 切换到下一个参数控件 |
| `Shift+Tab` | Pipeline | 切换到上一个参数控件 |
| `Ctrl+F` | Filmstrip | 聚焦搜索栏 |
| `/` | Pipeline | 聚焦插件搜索 |

### 10.2 DAG 交互规范

| 操作 | 行为 |
|------|------|
| **点击节点** | 选中该节点, 取消其他选中, 更新 ParameterPanel |
| **Ctrl+点击节点** | 切换该节点的选中状态 (多选) |
| **Shift+点击节点** | 范围选择 (从上次选中到当前) |
| **框选** | 在空白区域拖拽 → 矩形选框选择多个节点 |
| **拖拽节点** | 移动节点在画布上的位置 |
| **拖拽连接** | 从输出 Handle 拖到输入 Handle 创建连线 |
| **点击连线** | 选中该连线 |
| **双击节点** | 进入该节点的参数编辑 (聚焦 ParameterPanel) |
| **右键节点** | 显示上下文菜单: Delete / Duplicate / Enable/Disable / Reset |
| **右键空白** | 显示上下文菜单: Paste / Auto Layout / Zoom to Fit |
| **滚轮** | 缩放画布 (以鼠标位置为中心) |
| **中键拖拽** | 平移画布 |
| **Shift+滚轮** | 水平滚动画布 |
| **拖拽节点到边缘** | 自动滚动画布 |
| **Ctrl+A** | 全选所有节点 |
| **删除选中** | Delete 或 Backspace 键 |
| **拖拽选择** | 已选中多个节点时拖拽 → 整体移动 |

**DAG 视觉反馈**:
- 悬停 Handle: 放大 1.5 倍, 显示端口名 tooltip
- 拖拽连线中: 动态预览线 (从源 Handle 到鼠标位置)
- 不允许连接: 鼠标变为 `not-allowed`, 目标 Handle 变红
- 节点计算中: 右上角 StatusDot spin, 边显示流动动画

### 10.3 拖放交互规范

#### Plugin → DAG

| 阶段 | 行为 |
|------|------|
| 拖拽开始 | PluginCard 透明度 0.5, 创建拖拽预览 (ghost) |
| 拖拽悬停 (DAG) | DAG 画布显示放置位置指示器 (蓝色虚线框 + 节点预览) |
| 拖拽悬停 (非 DAG) | 显示不可放置光标 |
| 拖拽放置 | 在鼠标位置创建新节点, 执行 `usePipelineStore.addNode()` |
| 拖拽取消 | 无变化 |

实现: dnd-kit `useDraggable` + `useDroppable`

#### 文件拖放 (OS → Filmstrip)

| 阶段 | 行为 |
|------|------|
| 拖入窗口 | 全屏高亮覆盖层显示 "Drop images to import" |
| 拖入 Filmstrip | Filmstrip 区域显示焦点边框 |
| 拖入其他区域 | 仅全屏覆盖层提示 |
| 释放 | 调用 `invoke('add_files', paths)` → 刷新缩略图 |
| 格式不支持 | 显示 toast 提示不支持格式 |

### 10.4 参数编辑交互规范

| 操作 | 行为 | Debounce |
|------|------|----------|
| 滑块拖拽 | 实时更新本地值, 立即发送预览请求 | 50ms (拖拽中) |
| 滑块释放 | 锁定最终值, 发送最终更新 | 300ms (提交) |
| 数字输入 Enter | 提交新值 | 即时 |
| 数字输入失焦 | 提交新值 | 即时 |
| 下拉选择 | 即时提交 | 100ms |
| 开关切换 | 即时提交 | 100ms |
| 曲线点拖拽 | 实时更新 (同滑块) | 50ms |
| 颜色拾取 | 实时更新 | 50ms |
| 文件路径变更 | 即时提交 | 无 |

**覆盖编辑交互**:
| 操作 | 行为 |
|------|------|
| 点击 OverrideDot (继承) | 在当前层级设定值 (切换到覆盖模式) |
| 点击 OverrideDot (覆盖) | 显示覆盖菜单: 编辑 / 重置为继承 / 编写表达式 |
| 点击 OverrideDot (表达式) | 打开 ExpressionEditor |
| 编辑参数值 (覆盖模式) | 值自动保存到当前层级的覆盖记录 |
| 编辑参数值 (继承模式) | 自动在当前层级创建覆盖并编辑 |

---

## 第十一部分: 数据流

### 11.1 应用启动流

```
1. Tauri 启动 Rust 后端
   ├── 初始化 AppStateHandle
   │   ├── AppState (presets, library, settings)
   │   ├── CodecRegistry (注册所有编码器)
   │   ├── ThumbnailGenerator (初始化 LRU 缓存)
   │   └── BatchScheduler (初始化 rayon 线程池)
   ├── 加载持久化状态 (从 JSON 文件)
   └── 注册 10 个内置算子到 OpRegistry

2. Tauri 打开 WebView, 加载 frontend/dist/index.html

3. React 应用挂载
   ├── main.tsx → 渲染 <App />
   ├── App.tsx 初始化:
   │   ├── useAppStore.initializeSession()
   │   ├── usePluginStore.fetchPlugins() → invoke('list_plugins')*
   │   ├── useFilmstripStore.fetchFiles() → invoke('list_files')
   │   ├── useFilmstripStore.fetchGroups() → invoke('list_groups')
   │   ├── useSettingsStore.fetchSettings() → invoke('get_settings')
   │   └── usePipelineStore (初始化空 DAG)
   │
   *注: 内置算子从 OpRegistry 静态查询, 非插件加载

4. 初始视图: Develop 模式
   ├── Filmstrip 显示文件列表 (或 EmptyState)
   ├── PipelineEditor 显示空画布 + "Drag plugins here"
   └── ParameterPanel 显示 "Select a node to edit"
```

### 11.2 图片导入流

```
用户操作: 拖放文件到 Filmstrip 或点击 "Import" 按钮

1. 文件路径获取
   ├── 拖放: Tauri 的 onDragDropEvent → paths
   └── 按钮: invoke('dialog.open') → paths

2. 添加文件
   ├── useFilmstripStore.addFiles(paths)
   │   └── invoke('add_files', { paths }) → FileEntry[]
   │       └── Rust: 创建 FileEntry, 加入 FileLibrary
   ├── 刷新文件列表
   │   └── useFilmstripStore.fetchFiles()
   └── 请求缩略图
       ├── useFilmstripStore.selectedIds = newFiles
       └── invoke('read_thumbnails', { file_ids, size: 'small' })
           └── Rust: ThumbnailGenerator.get_or_generate() for each

3. UI 更新
   ├── ImageList 渲染新文件
   ├── ImageCard 显示灰色占位 → 收到 thumbnail_ready 事件后替换
   └── GroupTree 更新 (按拍摄日期自动分组)
```

### 11.3 DAG 编辑流

```
用户操作: 从 PluginBrowser 拖拽 "Exposure" 到 DAG 画布

1. 拖放完成
   ├── PluginCard.onDragStart → usePipelineStore.setDragData({ pluginId })
   ├── DAG 画布 onDrop → usePipelineStore.addNode(opDescriptor, position)
   │   ├── 创建 PipelineNode (ID, 位置, data)
   │   ├── ReactFlow 渲染新节点
   │   └── 自动选择新节点
   └── 参数面板显示 Exposure 参数

2. 用户连接节点
   ├── 从 ImageInput 输出 Handle 拖到 Exposure 输入 Handle
   ├── usePipelineStore.connectNodes(src, srcPort, dst, dstPort)
   │   └── 验证: 无环检测 (后端在 connect 时做?)
   └── ReactFlow 渲染新边

3. 用户选中节点
   ├── 点击 Exposure 节点
   ├── usePipelineStore.selectNodes(['exposure-1'])
   ├── ParameterPanel 加载 Exposure 的 JSON Schema
   └── schemaToParamRows() 渲染控件

4. 实时预览
   ├── 每次参数变化 → invoke('set_dag_param', { nodeId, params })
   ├── 后端重新计算 DAG → emit('preview_updated')
   └── 前端接收事件 → PreviewCanvas 更新显示
```

### 11.4 参数编辑流

```
用户操作: 在 ParameterPanel 拖拽 Exposure EV 滑块到 +1.5

1. 用户交互
   ├── SliderWidget.onDragStart()
   │   └── 切换 debounce 为 50ms
   ├── SliderWidget.onChange(1.5) (连续触发)
   │   ├── 更新本地参数值 (立即响应)
   │   ├── 检查覆盖状态
   │   │   ├── 继承模式 → useOverrideStore.setOverride() 创建覆盖
   │   │   └── 覆盖模式 → useOverrideStore.setOverride() 更新值
   │   └── debounce 50ms → usePipelineStore.updateParam(nodeId, 'ev', 1.5)
   └── SliderWidget.onDragEnd()
       └── 切换 debounce 为 300ms

2. 后端处理
   ├── invoke('set_dag_param', { node_id, params: { ev: 1.5 } })
   ├── Rust: 更新 NodeDescriptor 参数
   ├── DAG Executor: 标记下游节点 dirty → 重新计算
   └── emit('preview_updated', { node_id, image_id, status: 'ok' })

3. 前端响应
   ├── useTauriEvent('preview_updated') → PreviewCanvas 更新
   └── ParameterPanel StatusDot 更新为 'ok'
```

### 11.5 管线执行流

```
触发条件: DAG 参数变化、添加/删除节点、切换图像

1. 决定执行策略
   ├── 单文件编辑 → 实时预览 (仅重新计算受影响节点)
   └── 批处理 → 全管线执行所有文件

2. 实时预览执行
   ├── DAG Executor (Rust):
   │   ├── 拓扑排序
   │   ├── 逐层执行 (同一层节点并行)
   │   ├── 级联传播 (仅 dirty → 下游)
   │   └── 缓存 (每个节点缓存上次输出)
   ├── 事件:
   │   ├── DagEvent::NodeEvaluated(nodeId, duration_us)
   │   ├── DagEvent::EvaluationFailed(nodeId, error)
   │   └── DagEvent::EvaluationComplete
   └── 前端:
       ├── PipelineStatus 更新执行时间
       ├── 节点 StatusDot 更新 (ok/error)
       └── PreviewCanvas 显示最终输出

3. 错误处理
   ├── 单节点失败 → 该节点 StatusDot error, 继续执行其余节点
   ├── 严重错误 → 中止执行, 显示 toast 错误
   └── 依赖缺失 → 节点显示红色警告, 不执行
```

### 11.6 批量处理流

```
用户操作: 在 Batch 视图选择预设和文件, 点击 "Start Batch"

1. 准备批处理
   ├── useBatchStore.startBatch()
   ├── 验证: 选中预设? 选中文件? 输出目录?
   ├── invoke('run_batch', {
   │     preset_id: selectedPreset.id,
   │     file_ids: queue.map(f => f.file.id),
   │     output_dir: outputDir
   │   })
   └── 返回 batch_id (UUID)

2. 后端执行 (BatchScheduler)
   ├── 为每个文件创建 BatchTask
   ├── rayon par_iter 并行处理文件
   │   └── 每个文件: 读取 → 执行 DAG → 编码输出
   │       ├── 单文件失败 → 记录错误, 继续其他文件
   │       └── 成功 → 更新进度计数器
   ├── 每完成一个文件: emit('batch_progress', progress)
   └── 全部完成: emit('state_changed', { state_kind: 'batch' })

3. 前端进度更新
   ├── useTauriEvent('batch_progress') → useBatchStore.updateProgress()
   ├── BatchQueueRow 逐个更新状态
   │   ├── pending → processing (进度条) → success (绿色)
   │   └── error (红色 + 错误信息)
   ├── BatchProgress 更新总进度条和统计
   └── BatchLog 追加日志条目

4. 完成
   ├── useBatchStore.running = false
   ├── 显示完成通知 (toast)
   └── 用户可查看日志和错误
```

---

## 第十二部分: 开发阶段规划

### 12.1 阶段分解

SP4 分为 4 个实施阶段, 每个阶段 2-3 周:

#### Phase A: 基础框架 + 设计系统 (Week 1-2)

| 任务 | 组件 | 依赖 |
|------|------|------|
| A1 | Vite + React + TypeScript 项目脚手架 | 无 |
| A2 | Tauri 2 集成前端 (frontendDist, devUrl) | A1 |
| A3 | 设计系统 tokens.css + TypeScript 常量 | A1 |
| A4 | 全局样式 (reset.css, global.css) | A3 |
| A5 | Button 组件 (6 variants) | A3 |
| A6 | Icon 组件 (Phosphor Icons 集成) | A3 |
| A7 | Zustand 7 stores 骨架 (interface only) | A1 |
| A8 | Tauri IPC Hooks (useTauriCommand, useTauriEvent) | A2 |
| A9 | 类型定义 (schema.ts, widgets.ts, commands.ts, events.ts) | A1 |
| A10 | 布局框架 (TitleBar + StatusBar + 三面板布局) | A5 |

#### Phase B: 核心视图 (Week 3-5)

| 任务 | 组件 | 依赖 |
|------|------|------|
| B1 | Filmstrip: ImageCard + ImageList (虚拟滚动) | A7, A9 |
| B2 | Filmstrip: SidebarHeader + Toolbar + FilterBar + SortBar | B1 |
| B3 | Filmstrip: GroupTree + MultiSelectBar + EmptyState | B2 |
| B4 | PluginBrowser: PluginSearch + PluginCard | A9 |
| B5 | PipelineEditor: ReactFlow 集成 + DagNode + DagEdge | A9 |
| B6 | PipelineEditor: PipelineToolbar + MiniMap + PipelineStatus | B5 |
| B7 | PreviewView: PreviewCanvas + PreviewToolbar | A9 |
| B8 | PreviewView: InfoBar | B7 |
| B9 | ParameterPanel: PluginHeader + ControlPanel 骨架 | B5 |
| B10 | ContextBar + OverrideDot 覆盖系统 UI | B9 |

#### Phase C: 控件库 + 参数面板 (Week 5-7)

| 任务 | 组件 | 依赖 |
|------|------|------|
| C1 | SliderWidget 实现 | A9 |
| C2 | NumberWidget 实现 | A9 |
| C3 | EnumWidget 实现 | A9 |
| C4 | BoolWidget 实现 | A9 |
| C5 | TextWidget + FilePathInput 实现 | A9 |
| C6 | ColorPicker 实现 | A9 |
| C7 | CoordinateInput 实现 | A9 |
| C8 | CurveWidget 实现 (ToneCurve) | A9 |
| C9 | MaskHlsWidget + LensfunWidget + RectangleWidget + BrushWidget | A9 |
| C10 | WidgetRegistry + schemaToParamRows() | C1-C9 |
| C11 | ParamSection + ParamRow 实现 | C10 |
| C12 | ExpressionEditor 实现 | C10 |

#### Phase D: 批处理 + 设置 + 集成 (Week 7-9)

| 任务 | 组件 | 依赖 |
|------|------|------|
| D1 | BatchMode: BatchControls + BatchProgress | A9 |
| D2 | BatchMode: BatchQueue + BatchQueueRow (4 states) | D1 |
| D3 | BatchMode: BatchLog | D2 |
| D4 | SettingsDialog: 4 Tabs | A9 |
| D5 | 覆盖系统完整逻辑 (getEffectiveValue, 继承链) | B10, C11 |
| D6 | 多选覆盖处理 | D5 |
| D7 | 拖放集成 (Plugin→DAG + OS→Filmstrip) | B4, B5, B1 |
| D8 | 全局键盘快捷键 | A8 |
| D9 | 完整视图组合 (DevelopView, LibraryView, BatchView) | B1-D4 |
| D10 | 端到端测试 + Bug 修复 | D9 |

### 12.2 组件实施优先级

| 优先级 | 组件 | 理由 |
|--------|------|------|
| P0 | TitleBar + ModeSwitch | 应用骨架, 所有视图依赖 |
| P0 | StatusBar | 应用骨架 |
| P0 | Zustand 7 stores | 所有组件依赖状态 |
| P0 | Tauri IPC Hooks | 所有前端-后端通信 |
| P0 | Button 组件 | 全应用使用 |
| P1 | Filmstrip (ImageCard, ImageList) | 核心导航, 图库视图 |
| P1 | PipelineEditor (DagNode, DagEdge) | 核心编辑器 |
| P1 | PreviewCanvas | 核心预览 |
| P1 | ParameterPanel (骨架) | 核心编辑 |
| P1 | PluginBrowser | 添加节点到 DAG |
| P2 | SliderWidget + NumberWidget | 最常用控件 |
| P2 | EnumWidget + BoolWidget | 常用控件 |
| P2 | FilePathInput | Input/Output 节点必需 |
| P2 | ContextBar + OverrideDot | 覆盖系统基础 |
| P3 | ColorPicker + CurveWidget | 专用控件, 使用频率较低 |
| P3 | CoordinateInput | 几何节点使用 |
| P3 | MaskHlsWidget + LensfunWidget + RectangleWidget + BrushWidget | 未来扩展控件 |
| P3 | ExpressionEditor | 高级功能 |
| P3 | BatchMode 全套 | 批量处理 |
| P3 | SettingsDialog | 配置管理 |
| P4 | 动画/过渡微调 | 视觉打磨 |
| P4 | 右键菜单 | UX 增强, 非核心 |
| P4 | 拖放交互视觉反馈 | UX 增强 |

---

## 附录 A: 10 个后端算子完整清单

| # | 算子 ID | 显示名称 | 类别 | Schema 参数 |
|---|---------|---------|------|-------------|
| 1 | `image.input` | Image Input | Input | `source: string` |
| 2 | `image.output` | File Output | Output | `destination: string`, `format: enum[png,jpeg,tiff,webp,jpeg-xl,avif,heif]` |
| 3 | `image.exposure` | Exposure | Filter | `ev: number[-10..10, default=0]` |
| 4 | `image.tone_curve` | Tone Curve | Transform | `curve_r: number[0..1][]`, `curve_g: number[0..1][]`, `curve_b: number[0..1][]` |
| 5 | `image.levels` | Levels | Transform | `black_point: number[0..1, default=0]`, `white_point: number[0..1, default=1]`, `gamma: number[0.01..10, default=1]` |
| 6 | `image.white_balance` | White Balance | Color | `temperature: number[2000..10000, default=5500]`, `tint: number[-100..100, default=0]` |
| 7 | `image.contrast` | Contrast/Sat/Vibrance | Filter | `contrast: number[-1..1, default=0]`, `saturation: number[0..2, default=1]`, `vibrance: number[0..2, default=1]` |
| 8 | `image.crop_rotate_flip` | Crop / Rotate / Flip | Geometry | `x: int`, `y: int`, `width: int`, `height: int`, `angle: number[0..360]`, `flip_h: bool`, `flip_v: bool` |
| 9 | `image.metadata` | Metadata | Metadata | `tag: string`, `value: string` |
| 10 | `image.color_space` | Color Space | Color | `from: enum[...7], default=srgb`, `to: enum[...7], default=srgb`, `intent: enum[4], default=relative` |

## 附录 B: 14 种 WidgetKind 枚举变体

| # | 枚举值 | 对应组件 | schema 触发条件 |
|---|--------|---------|----------------|
| 1 | `slider` | SliderWidget | `type: "number"` + `minimum` + `maximum` |
| 2 | `number` | NumberWidget | `type: "number"`/`"integer"` 无范围 |
| 3 | `enum` | EnumWidget | `type: "string"` + `enum` |
| 4 | `bool` | BoolWidget | `type: "boolean"` |
| 5 | `color` | ColorPicker | `widget: "color"` |
| 6 | `point` | CoordinateInput | `widget: "point"` 或 `type: "array"` + length 2 |
| 7 | `size` | CoordinateInput | `widget: "size"` 或包含 width/height |
| 8 | `path` | FilePathInput | `widget: "path"` |
| 9 | `curve` | CurveWidget | `widget: "curve"` 或 `type: "array"` + tone curve schema |
| 10 | `mask_hls` | MaskHlsWidget | `widget: "mask_hls"` |
| 11 | `lensfun` | LensfunWidget | `widget: "lensfun"` |
| 12 | `rectangle` | RectangleWidget | `widget: "rectangle"` |
| 13 | `brush` | BrushWidget | `widget: "brush"` |

## 附录 C: 22 个 Tauri 命令快速参考

```
文件管理:    C1 list_files        无参数          → FileEntry[]
             C2 add_files         paths:string[]  → FileEntry[]
             C3 remove_files      file_ids:Uuid[] → void
             C4 read_file         file_id:Uuid    → (SharedImage, MetaDataBag)
             C5 read_thumbnails   file_ids:Uuid[], size:string → SharedImage[]
分组管理:    C6 create_group      name:string, file_ids:Uuid[] → Uuid
             C7 list_groups       无参数          → FileGroup[]
             C8 delete_group      group_id:Uuid   → void
             C9 add_to_group      group_id:Uuid, file_ids:Uuid[] → void [stub]
预设管理:    C10 get_preset       preset_id:Uuid  → Preset
             C11 save_preset      preset:Preset   → void
             C12 list_presets     无参数          → Preset[]
DAG/参数:    C13 set_dag_param    node_id:Uuid, params:Value → void
批处理:      C14 run_batch        preset_id:Uuid, file_ids:Uuid[], output_dir:string → Uuid
             C15 run_batch_cancel batch_id:Uuid   → void
             C16 get_batch_state  batch_id:Uuid   → string [stub]
             C17 get_dag_state    batch_id:Uuid   → string [stub]
             C18 get_error_log    batch_id:Uuid   → string [stub]
设置:        C19 get_settings     无参数          → Settings
             C20 set_settings     value:Settings  → void
地理编码:    C21 geocode_query    query:string    → string [stub]
             C22 geocode_search   address:string  → string [stub]
```

## 附录 D: 6 个 Tauri 事件快速参考

```
E1 batch_progress    { batch_id, done, total, current_file, success, failed }
E2 preview_updated   { node_id, image_id, status }
E3 thumbnail_ready   { file_id, size, image_id }
E4 log_error         { file_id?: Uuid, error: string }
E5 state_changed     { state_kind: string }
E6 settings_changed  无 payload
```

---

> **文档结束** — SP4 前端设计规格书, 2026-07-24
> 
> 本文档覆盖: 三层架构 / 项目结构 / 设计系统(颜色/字体/间距/阴影/圆角/动画) / 控件库(14 种 Widget) / 按钮与指示器(6 type) / 9 个主要视图组件 / 四级覆盖系统 / 7 个 Zustand Store / 22 Tauri Commands / 6 Tauri Events / 4 个前端 Hooks / 全局键盘快捷键(24+) / DAG 交互规范 / 拖放规范 / 参数编辑规范 / 6 个数据流 / 4 阶段 + P0-P4 实施优先级
