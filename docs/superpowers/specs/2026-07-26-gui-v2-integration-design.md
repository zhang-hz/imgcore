# GUI V2 集成设计 — 完整软件实现方案

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-26
> **基于**: 10 个子组件设计 (2026-07-26 系列) + 后端 API v2 设计 + 三层架构
> **设计语言**: Fluent 2 深色主题
> **技术栈**: Tauri v2 + React 19 + TypeScript + @fluentui/react-components v9 + React Flow 12 + Zustand 5

---

## 目录

1. [整体架构](#1-整体架构)
2. [目录结构与组件树](#2-目录结构与组件树)
3. [Store-API 绑定设计](#3-store-api-绑定设计)
4. [关键数据流](#4-关键数据流)
5. [补充组件与交互细节](#5-补充组件与交互细节)
6. [设计决策记录](#6-设计决策记录)
7. [实施计划](#7-实施计划)

---

## 1. 整体架构

### 1.1 架构层次

```
┌─── 路由层 ───────────────────────────────────────────────────┐
│  AppRouter → 模式状态驱动 → React.lazy(LibView/DevView/BatchView) │
├─── 容器层 ───────────────────────────────────────────────────┤
│  TitleBar (44px) | StatusBar (36px) | 模式容器                │
│  每个模式容器装配对应面板组合                                   │
├─── 面板层 ───────────────────────────────────────────────────┤
│  Filmstrip | PreviewCanvas | DAGEditor | ParameterPanel       │
│  BatchQueue | BatchProgress | BatchParams | InfoPanel         │
├─── 组件层 ───────────────────────────────────────────────────┤
│  ~70 个组件：ImageCard | PluginCard | DagNode | Widgets 等     │
├─── 状态层 ───────────────────────────────────────────────────┤
│  7 个 Zustand Store，每个拥有独立的 actions 和 API 绑定         │
├─── API 适配层 ───────────────────────────────────────────────┤
│  56 个 invoke wrapper + 6 种事件 listener 统一路由             │
├─── 基础设施层 ───────────────────────────────────────────────┤
│  hooks (useKeyboard / useDrag / useTheme) | utils | types     │
└──────────────────────────────────────────────────────────────┘
```

### 1.2 架构原则

1. **容器-组件模式**：容器连接 Store 和事件，纯展示组件仅接收 props
2. **单向数据流**：用户操作 → Store action → API invoke → 后端 → event → Store → UI
3. **Store/API 分离**：API 适配层是纯函数，Store 负责状态管理和中间逻辑
4. **状态驱动路由**：3 种模式由 Zustand `useAppStore.mode` 驱动，非 URL 路由
5. **前端主导 + 后端同步**：实时操作（拖拽、缩放）前端处理，关键操作（保存、执行）invoke 后端

### 1.3 三层视图模式

| 模式 | 快捷键 | 左栏 | 中栏 | 右栏 |
|------|--------|------|------|------|
| **Library** | Ctrl+1 | Filmstrip (272px) | Gallery 网格 (flex:1) | Info 面板 (~320px) |
| **Develop** | Ctrl+2 | Filmstrip + PluginBrowser (272px) | DAG Editor + Preview Canvas (flex:1) | ParameterPanel (440px) |
| **Batch** | Ctrl+3 | BatchQueue (~35%) | BatchProgress (flex:1) | BatchParams (~25%) |

---

## 2. 目录结构与组件树

### 2.1 完整目录结构

```
src/
├── App.tsx                           # 根：TitleBar + Router + StatusBar
├── main.tsx                          # 入口：初始化主题/事件/Store
│
├── routes/
│   ├── LibraryView.tsx               # Library 模式容器
│   ├── DevelopView.tsx               # Develop 模式容器
│   └── BatchView.tsx                 # Batch 模式容器
│
├── components/
│   ├── layout/
│   │   ├── TitleBar.tsx              # 44px，应用图标+名称+ModeSwitch+后端状态+设置
│   │   ├── StatusBar.tsx             # 36px，三段式：后端+文件 | 模式+状态 | 资源
│   │   ├── ResizablePanel.tsx        # 通用可调宽面板（含折叠态12px）
│   │   └── Splitter.tsx              # 4px 拖拽分割线
│   │
│   ├── filmstrip/
│   │   ├── Filmstrip.tsx             # 容器
│   │   ├── SidebarHeader.tsx         # "LIBRARY · 12 images"
│   │   ├── FilmstripToolbar.tsx      # Import / Clear / Sort
│   │   ├── FilterBar.tsx             # 搜索框 + 类型过滤
│   │   ├── MultiSelectBar.tsx        # 条件显示多选操作栏
│   │   ├── ImageList.tsx             # 虚拟滚动容器
│   │   ├── ImageCard.tsx             # 三态（默认/选中/多选）+ 评级 + OverrideDot
│   │   ├── GroupChips.tsx            # 紧凑芯片式分组
│   │   └── EmptyState.tsx            # 引导提示
│   │
│   ├── dag/
│   │   ├── PipelineToolbar.tsx       # Undo/Redo/Delete/Validate/Zoom
│   │   ├── PipelineEditor.tsx        # ReactFlow 容器
│   │   ├── DagNode.tsx              # 自定义节点（图标点+名称+Badge+状态点+端口）
│   │   ├── DagEdge.tsx              # 自定义边（bezier+计算中虚线动画）
│   │   ├── MiniMap.tsx              # 130×80px 缩略导航
│   │   ├── ContextMenu.tsx          # 通用右键菜单
│   │   └── Port.tsx                 # 输入/输出端口
│   │
│   ├── preview/
│   │   ├── PreviewCanvas.tsx        # 方格棋盘背景 + 图像区
│   │   ├── PreviewToolbar.tsx       # 一体顶部栏（文件信息+缩放+对比+全屏）
│   │   └── BeforeAfterToggle.tsx    # [Original] [After] 按钮组
│   │
│   ├── plugins/
│   │   ├── PluginBrowser.tsx         # 容器
│   │   ├── PluginCard.tsx            # 可拖拽卡片（图标+名称+类别+拖拽把手）
│   │   ├── PluginSearch.tsx          # 搜索框
│   │   └── DragOverlay.tsx           # 拖拽中预览卡片
│   │
│   ├── params/
│   │   ├── ParameterPanel.tsx        # 容器
│   │   ├── ContextBar.tsx            # 4 级覆盖层级：All/Template/Group/Image
│   │   ├── PluginHeader.tsx          # 40×40px 图标+名称+ID+标签+描述
│   │   ├── ControlPanel.tsx          # 可滚动参数容器
│   │   ├── ParamSection.tsx          # 可折叠参数分组 + Badge
│   │   ├── ParamRow.tsx              # 标签(90px) + Widget + OverrideDot
│   │   ├── OverrideDot.tsx           # 三态：空心/黄实心/紫实心
│   │   ├── ExpressionEditor.tsx      # 紫色主题表达式输入
│   │   └── widgets/
│   │       ├── SliderWidget.tsx      # 轨道4px + Thumb 16px
│   │       ├── NumberWidget.tsx      # 数字输入
│   │       ├── EnumWidget.tsx        # 下拉选择
│   │       ├── BoolWidget.tsx        # Switch 34×18px
│   │       ├── ColorWidget.tsx       # 色块+拾色器
│   │       ├── PathWidget.tsx        # 路径输入+文件选择
│   │       └── CurveWidget.tsx       # Canvas 曲线编辑
│   │
│   ├── info/
│   │   ├── InfoPanel.tsx             # Library 右侧信息面板
│   │   ├── ExifView.tsx              # 相机/镜头/焦距/光圈/快门/ISO
│   │   ├── HistogramView.tsx         # RGB 直方图 ~60px
│   │   └── RatingEditor.tsx          # 1-5 星 + 颜色标签
│   │
│   ├── batch/
│   │   ├── BatchQueue.tsx            # 左栏队列面板
│   │   ├── QueueItem.tsx             # 五态：pending/processing/success/error/retry
│   │   ├── BatchProgress.tsx         # 中栏进度面板
│   │   ├── StatCards.tsx             # 4 格统计
│   │   ├── StageProgress.tsx         # 4 段管线阶段指示
│   │   ├── TimelineLog.tsx           # 时间线日志
│   │   └── BatchParams.tsx           # 右栏参数面板
│   │
│   ├── settings/
│   │   ├── SettingsDialog.tsx        # 640px 模态对话框
│   │   ├── FormSection.tsx           # 表单分组
│   │   ├── FormRow.tsx               # 标签(140px) + 控件 + 描述
│   │   └── tabs/
│   │       ├── GeneralTab.tsx        # 主题/语言/缓存
│   │       ├── BackendTab.tsx        # RAW引擎/线程/GPU
│   │       ├── OutputTab.tsx         # 格式/编码器/输出目录
│   │       └── AdvancedTab.tsx       # API Key/插件/日志
│   │
│   └── shared/
│       ├── Modal.tsx
│       ├── Button.tsx
│       ├── Badge.tsx
│       ├── Spinner.tsx
│       ├── Skeleton.tsx
│       ├── Toast.tsx
│       └── Tooltip.tsx
│
├── stores/
│   ├── useAppStore.ts               # 应用元状态 + 文件库
│   ├── usePipelineStore.ts           # DAG 编辑 + zundo 50步
│   ├── useFilmstripStore.ts          # 缩略图面板状态
│   ├── usePluginStore.ts             # 插件浏览器状态
│   ├── useOverrideStore.ts           # 四级覆盖系统
│   ├── useSettingsStore.ts           # 应用设置
│   └── useBatchStore.ts              # 批处理状态
│
├── api/
│   ├── client.ts                     # invoke/event 基础封装
│   ├── files.ts                      # 10 个命令
│   ├── operators.ts                  # 3 个命令
│   ├── pipeline.ts                   # 18 个命令
│   ├── groups.ts                     # 7 个命令
│   ├── presets.ts                    # 3 个命令
│   ├── batch.ts                      # 7 个命令
│   ├── preview.ts                    # 3 个命令
│   ├── settings.ts                   # 2 个命令
│   ├── system.ts                     # 4 个命令
│   └── events.ts                     # 6 种事件统一路由
│
├── hooks/
│   ├── useKeyboard.ts                # 15+ 快捷键绑定
│   ├── useResize.ts                  # 面板拖拽调整
│   ├── useDragToDAG.ts               # @dnd-kit 插件→DAG 拖拽
│   ├── useTheme.ts                   # 主题切换（dark/light/system）
│   ├── usePing.ts                    # 5s 健康检测轮询
│   └── useEvent.ts                   # Tauri 事件订阅封装
│
├── types/
│   ├── api.ts                        # 56 个命令的 Request/Response 类型
│   ├── events.ts                     # 6 种事件 Payload 类型
│   ├── pipeline.ts                   # PipelineNode/Edge/Graph
│   ├── file.ts                       # FileEntry/FileMetadata
│   ├── plugin.ts                     # OperatorDescriptor/Schema
│   └── settings.ts                   # Settings 结构
│
├── utils/
│   ├── debounce.ts                   # 防抖工具
│   ├── format.ts                     # 文件大小/时间格式化
│   └── color.ts                      # 颜色工具
│
└── styles/
    ├── tokens.css                    # CSS 设计令牌
    ├── global.css                    # 全局样式
    └── components/                   # 组件级样式文件
```

### 2.2 组件树（Develop 模式）

```
<DevelopView>
├── <ResizablePanel side="left" defaultSize={272}>
│   ├── <Filmstrip>
│   │   ├── <SidebarHeader />          # "LIBRARY · 12 images"
│   │   ├── <FilmstripToolbar />       # Import / Clear / Sort
│   │   ├── <FilterBar />              # 搜索 + 类型过滤
│   │   ├── <MultiSelectBar />         # 条件显示
│   │   ├── <ImageList>                # 虚拟滚动
│   │   │   └── <ImageCard /> × N     # 缩略图卡片
│   │   └── <GroupChips />            # 分组芯片
│   │
│   └── <PluginBrowser>                # 水平分隔线下方
│       ├── <PluginHeader />           # "PLUGINS · 14"
│       ├── <PluginSearch />           # 搜索框
│       └── <PluginList>
│           └── <PluginCard /> × 14   # 可拖拽
│
├── <Splitter direction="vertical">    # 上下 50%/50%
│   ├── <PipelineEditor>              # ReactFlow
│   │   ├── <PipelineToolbar />       # 单行工具栏
│   │   └── <ReactFlow>              # 画布
│   │       ├── <Background />       # 网格
│   │       ├── <DagNode /> × N     # 自定义节点
│   │       ├── <DagEdge /> × N     # 自定义边
│   │       ├── <MiniMap />          # 缩略导航
│   │       └── <ContextMenu />      # 右键菜单
│   │
│   └── <PreviewCanvas>               # 下方 50%
│       ├── <PreviewToolbar />        # 一体顶部栏
│       └── <Canvas>                  # 方格棋盘 + 图像区
│
└── <ResizablePanel side="right" defaultSize={440}>
    └── <ParameterPanel>
        ├── <PanelHeader />          # "PLUGIN DETAILS · transform"
        ├── <ContextBar />           # All/Template/Group/Image
        ├── <PluginHeader />         # 图标+名称+标签+描述
        ├── <ControlPanel>           # 可滚动
        │   ├── <ParamSection>       # 可折叠分组
        │   │   └── <ParamRow> × N  # 标签+Widget+OverrideDot
        │   └── <ExpressionEditor /> # 紫色主题
        └── <AuxView />              # 曲线/HSL
```

---

## 3. Store-API 绑定设计

### 3.1 总体绑定图

| Store | 绑定的 API 命令数 | 订阅事件 | 跨 Store 依赖 | 初始化时机 |
|-------|:-----------------:|:---------:|:--------------:|:----------:|
| `useAppStore` | 4 | `state_changed` | — | 启动时 |
| `useFilmstripStore` | 7 | `thumbnail_ready` | `useAppStore.files` | 文件加载后 |
| `usePipelineStore` | 18 | `preview_updated` | `usePluginStore.schemas` | 进入 Develop |
| `usePluginStore` | 3 | — | — | 启动时 |
| `useOverrideStore` | 1 (通过 set_params) | — | `usePipelineStore` | 首次选中节点 |
| `useSettingsStore` | 2 | `settings_changed` | — | 设置打开时 |
| `useBatchStore` | 6 | `batch_progress`, `log_error` | `useAppStore.files` | 进入 Batch |

### 3.2 各 Store 详细定义

#### 3.2.1 `useAppStore` — 应用元状态

```typescript
interface AppState {
  mode: 'library' | 'develop' | 'batch'
  files: FileEntry[]
  selectedFileIds: Set<string>
  selectedFileId: string | null

  backendStatus: 'connected' | 'connecting' | 'disconnected'
  systemInfo: SystemInfo | null
}

interface AppActions {
  setMode: (mode: AppMode) => void
  loadFiles: () => Promise<void>
  addFiles: (paths: string[]) => Promise<void>
  removeFiles: (ids: string[]) => Promise<void>
  selectFile: (id: string, multi?: boolean) => void
  selectRange: (fromId: string, toId: string) => void
  clearSelection: () => void
  sendToBatch: () => void
  pingBackend: () => Promise<void>
  loadSystemInfo: () => Promise<void>
  onStateChanged: (payload: StateChangedPayload) => void
}
```

**API 映射：** `files.list`、`files.add`、`files.remove`、`system.ping`、`system.info` → event `state_changed`

#### 3.2.2 `useFilmstripStore` — 胶片面板

```typescript
interface FilmstripState {
  sortBy: 'name' | 'date' | 'rating' | 'size'
  sortOrder: 'asc' | 'desc'
  filterText: string
  filterType: 'all' | 'image' | 'raw'
  thumbnails: Map<string, ThumbnailEntry>
  groups: FileGroup[]
  activeGroupId: string | null
}

interface FilmstripActions {
  loadThumbnails: (ids: string[], size: ThumbnailSize) => Promise<void>
  setSort: (by: string, order: string) => void
  setFilter: (text: string) => void

  loadGroups: () => Promise<void>
  createGroup: (name: string) => Promise<void>
  renameGroup: (id: string, name: string) => Promise<void>
  removeGroup: (id: string) => Promise<void>
  addFilesToGroup: (groupId: string, fileIds: string[]) => Promise<void>
  removeFilesFromGroup: (groupId: string, fileIds: string[]) => Promise<void>
  setGroupColor: (groupId: string, color: string) => Promise<void>

  onThumbnailReady: (payload: ThumbnailReadyPayload) => void
}
```

**API 映射：** `files.thumbnails`、`groups.*` (7 个) → event `thumbnail_ready`

#### 3.2.3 `usePipelineStore` — DAG 管线

```typescript
interface PipelineState {
  nodes: PipelineNode[]
  edges: PipelineEdge[]
  graphMeta: GraphMetadata
  selectedNodeId: string | null
  selectedEdgeId: string | null
  pipelineState: 'idle' | 'computing' | 'done' | 'error'
  executionProgress: number | null
  // zundo 跟踪: nodes + edges 变更历史，50 步
}

interface PipelineActions {
  loadGraph: () => Promise<void>
  saveGraph: () => Promise<void>
  savePipelineAs: (name: string) => Promise<void>
  loadPipeline: (presetId: string) => Promise<void>

  addNode: (opId: string, pos: Position) => Promise<void>
  removeNode: (id: string) => Promise<void>
  renameNode: (id: string, label: string) => Promise<void>
  copyNode: (id: string) => Promise<PipelineNode>
  duplicateNode: (id: string, offset: Position) => Promise<void>
  toggleNode: (id: string) => Promise<void>

  connectNodes: (src: string, sPort: string, tgt: string, tPort: string) => Promise<void>
  disconnectNodes: (edgeId: string) => Promise<void>

  setNodeParams: (nodeId: string, params: Record<string, unknown>) => Promise<void>
  getNodeParams: (nodeId: string) => Promise<Record<string, unknown>>

  execute: () => Promise<void>
  validate: (nodeId?: string) => Promise<ValidationResult>
  getStatus: () => Promise<PipelineStatus>
  getLogs: (maxCount?: number) => Promise<LogEntry[]>

  // 纯前端
  selectNode: (id: string | null) => void
  selectEdge: (id: string | null) => void
  moveNode: (id: string, pos: Position) => void
  undo: () => void
  redo: () => void

  onPreviewUpdated: (payload: PreviewUpdatedPayload) => void
}
```

**API 映射：** `pipeline.*` (18 个) → event `preview_updated`

#### 3.2.4 `usePluginStore` — 插件浏览器

```typescript
interface PluginState {
  plugins: OperatorDescriptor[]
  categories: OpCategoryDef[]
  schemas: Map<string, OperatorSchema>  // LRU 缓存
  searchQuery: string
  selectedPluginId: string | null
  // computed
  filteredPlugins: OperatorDescriptor[]
}

interface PluginActions {
  loadPlugins: () => Promise<void>
  loadCategories: () => Promise<void>
  loadSchema: (opId: string) => Promise<OperatorSchema>
  selectPlugin: (id: string | null) => void
  setSearch: (query: string) => void
}
```

**API 映射：** `operators.list`、`operators.categories`、`operators.schema`

#### 3.2.5 `useOverrideStore` — 四级覆盖

```typescript
type OverrideLevel = 'all' | 'template' | 'group' | 'image'

interface OverrideState {
  activeLevel: OverrideLevel
  overrides: Record<OverrideLevel, Record<string, Record<string, unknown>>>
}

interface OverrideActions {
  setLevel: (level: OverrideLevel) => void
  setOverride: (nodeId: string, key: string, value: unknown, level?: OverrideLevel) => void
  clearOverride: (nodeId: string, key: string, level?: OverrideLevel) => void
  getEffectiveValue: (nodeId: string, key: string) => unknown
  hasOverride: (nodeId: string, key: string, level?: OverrideLevel) => boolean
  getOverrideStatus: (nodeId: string, key: string) => 'inherited' | 'override' | 'expression'
}
```

**提交路径：** OverrideStore 合并多级值 → `pipelineStore.setNodeParams()` → API

#### 3.2.6 `useSettingsStore` — 应用设置

```typescript
interface SettingsState {
  settings: Settings | null
  isDirty: boolean
  activeTab: 'general' | 'backend' | 'output' | 'advanced'
}

interface SettingsActions {
  loadSettings: () => Promise<void>
  saveSettings: () => Promise<void>
  updateSetting: <K extends keyof Settings>(key: K, value: Settings[K]) => void
  resetSettings: () => void
  setActiveTab: (tab: string) => void
  onSettingsChanged: () => void
}
```

**API 映射：** `settings.get`、`settings.set` → event `settings_changed`

#### 3.2.7 `useBatchStore` — 批处理

```typescript
interface BatchState {
  queue: BatchItemStatus[]
  status: BatchFullStatus | null
  params: BatchParams
  isRunning: boolean
  isPaused: boolean
  logs: TimelineEntry[]
}

interface BatchActions {
  loadStatus: () => Promise<void>
  startBatch: (presetId: string, fileIds: string[]) => Promise<void>
  pauseBatch: () => Promise<void>
  resumeBatch: () => Promise<void>
  cancelBatch: () => Promise<void>
  retryItems: (fileIds: string[]) => Promise<void>
  updateParams: (params: Partial<BatchParams>) => void
  clearQueue: () => void
  onBatchProgress: (payload: BatchProgressPayload) => void
}
```

**API 映射：** `batch.*` (6 个) → event `batch_progress`

### 3.3 事件订阅机制

```typescript
// api/events.ts — 统一事件路由
export function setupEventListeners(stores: {
  app: typeof useAppStore
  filmstrip: typeof useFilmstripStore
  pipeline: typeof usePipelineStore
  batch: typeof useBatchStore
  settings: typeof useSettingsStore
}) {
  listen<AppEvent>('app_event', (event) => {
    const { kind } = event.payload

    switch (kind) {
      case 'batch_progress':
        stores.batch.getState().onBatchProgress(event.payload)
        break
      case 'preview_updated':
        stores.pipeline.getState().onPreviewUpdated(event.payload)
        break
      case 'thumbnail_ready':
        stores.filmstrip.getState().onThumbnailReady(event.payload)
        break
      case 'log_error':
        handleLogError(event.payload)
        break
      case 'state_changed':
        stores.app.getState().onStateChanged(event.payload)
        break
      case 'settings_changed':
        stores.settings.getState().onSettingsChanged()
        break
    }
  })
}
```

### 3.4 API 适配层封装模式

```typescript
// api/client.ts — 基础封装
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export const api = {
  invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    return invoke<T>(cmd, args).catch((err) => {
      // 统一错误处理：Toast + 日志
      handleApiError(err)
      throw err
    })
  },
  listen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
    return listen<T>(event, ({ payload }) => handler(payload))
  }
}

// api/files.ts — 文件模块示例
import { api } from './client'
import type { FileEntry, FileMetadata, HistogramData, ThumbnailSize } from '../types/api'

export const filesApi = {
  list:       ()                          => api.invoke<FileEntry[]>('files.list'),
  add:        (paths: string[])           => api.invoke<FileEntry[]>('files.add', { paths }),
  remove:     (fileIds: string[])         => api.invoke<void>('files.remove', { fileIds }),
  read:       (fileId: string)            => api.invoke<SharedImage>('files.read', { fileId }),
  thumbnails: (fileIds: string[], size: ThumbnailSize) =>
    api.invoke<SharedImage[]>('files.thumbnails', { fileIds, size }),
  metadata:   (fileId: string)            => api.invoke<FileMetadata>('files.metadata', { fileId }),
  histogram:  (fileId: string, bins?: number) =>
    api.invoke<HistogramData>('files.histogram', { fileId, bins }),
  setRating:  (fileId: string, rating: number | null, colorLabel?: string) =>
    api.invoke<void>('files.set_rating', { fileId, rating, colorLabel }),
  setTags:    (fileId: string, tags: string[]) =>
    api.invoke<void>('files.set_tags', { fileId, tags }),
  openDialog: (multiple: boolean) =>
    api.invoke<string[]>('files.open_dialog', { multiple }),
}
```

---

## 4. 关键数据流

### 4.1 插件拖入 → 创建节点

```
拖拽: PluginCard (onDragStart)
  → @dnd-kit DragOverlay
  → DAG Canvas (onDrop)
  → 读取 { opId, position }

Store: pipelineStore.addNode(opId, position)
  → api.pipeline.addNode(opId, position)     ← invoke
  → 返回 PipelineNode { id, opId, pos, ... }
  → nodes.push(newNode)

UI: ReactFlow re-render → DagNode 显示 → 自动选中
PluginBrowser: 原卡片恢复 opacity: 1
DragOverlay: 消失

错误: operator_not_found → Toast "插件不存在"
```

### 4.2 参数编辑 → 预览更新

```
SliderWidget: onChange(value) → 本地即时响应
  → 300ms debounce
  → pipelineStore.setNodeParams(nodeId, params)
    → api.pipeline.set_params(nodeId, params)
      → 后端更新参数 + 标记 dirty + 触发重算
      → emit preview_updated { status: 'recomputing' }

前端事件路由:
  preview_updated { status: 'recomputing' }
    → Preview Canvas: 脉冲动画
    → DagNode: 状态点蓝脉冲
  preview_updated { status: 'ok', image_url }
    → Preview Canvas: 显示新图像
    → DagNode: 状态点绿

中止: 用户继续调整 → 新 debounce → cancel 旧渲染 → 重发
```

### 4.3 模式切换 → 面板切换

```
TitleBar: 点击 Batch / Ctrl+3
  → appStore.setMode('batch')
  → App.tsx 条件渲染: {mode === 'develop' && <DevelopView />}
  → 150ms fadeOut → 切换组件 → fadeIn

Store 持久化:
  usePipelineStore → 保持（返回 Develop 时恢复）
  useAppStore.selectedFileId → 保持
  useFilmstripStore → 保持
  useBatchStore → 若 active 则保持

面板尺寸: localStorage 存储每个模式的面板宽度 → 切换时恢复
```

### 4.4 批处理启动 → 完成

```
▶ Start → batchStore.startBatch()
  → 锁定参数（只读）
  → api.batch.start(presetId, fileIds, params)
  → 返回 batchId → status.state = 'running'

运行中: 每完成一个文件 → emit batch_progress
  → 更新 queue/statistics/logs → UI 实时刷新

⏸ Pause: api.batch.pause → 等待当前文件完成 → emit paused
▶ Resume: api.batch.resume → 继续处理
■ Stop: api.batch.cancel → 清空队列

完成: emit { state: 'completed' } → 最终统计 → StatusBar 更新
错误: 文件失败 → emit { failed: N } → QueueItem 红点 ✗ + Retry
```

### 4.5 同步策略

| 操作类型 | 策略 | 原因 |
|---------|------|------|
| 节点拖拽移动 | 纯前端 (ReactFlow) | 实时响应必需 |
| 参数滑块拖拽 | 前端 debounce 300ms | 避免高频 invoke |
| DAG 添加/删除节点 | invoke + 前端更新 | 后端是权威源（ID 生成、验证） |
| 管线保存 | Ctrl+S 触发 invoke | 明确保存点 |
| 缩略图生成 | 请求 + 后端事件推送 | 异步生成 |
| 批处理进度 | 全后端事件驱动 | 后端是唯一状态源 |
| 模式切换 | 纯前端 | 无需后端参与 |
| 健康检测 | 5s 轮询 system.ping | 简单心跳 |

---

## 5. 补充组件与交互细节

### 5.1 拖拽系统协议 (`@dnd-kit`)

```typescript
// 拖拽数据传输协议
interface PluginDragData {
  type: 'plugin'
  opId: string
  category: string
  icon: string
  displayName: string
}

// DnD 状态机
| 阶段 | PluginCard | DragOverlay | DAG Canvas |
|------|-----------|-------------|------------|
| 开始拖拽 | opacity: 0.5 | 跟随光标 | — |
| 悬停画布 | opacity: 0.5 | 同左 | 边框高亮 2px dashed brandFg1 |
| 释放 | opacity: 1 | 消失 | 创建节点 + 200ms 弹入 |
| 拖出范围 | opacity: 1 | 消失 | 取消 |
```

### 5.2 右键菜单系统

```typescript
// 统一 ContextMenu 组件
// 样式：--neutralBg3 背景, --neutralStroke1 边框, 圆角 6px, min 160px, shadow16

| 右键位置 | 菜单项 |
|---------|--------|
| DAG 节点 | Rename, Copy, Duplicate, —, Validate, Disable, —, Delete |
| DAG 边 | Delete Connection |
| 画布空白 | Validate All, Auto Layout, —, Paste (有剪贴板时) |
| ImageCard | Remove from Library, —, Add to Group ▸, —, Set Rating ▸, Set Tags |
| Preview 画布 | Zoom to 100%, Zoom to Fit, —, Copy Image |
```

### 5.3 Toast 通知系统

```typescript
interface Toast {
  id: string
  type: 'success' | 'error' | 'warning' | 'info'
  title: string
  message?: string
  duration: number     // 默认: success=3000, error=8000, warning=5000
  action?: { label: string; onClick: () => void }
}

// 容器: fixed bottom-right, z-index 10000
// 动画: slide-in 200ms, fade-out 300ms
// 最大同时显示: 5 条, 超出自动合并同类

| 场景 | Toast 类型 | 消息 |
|------|-----------|------|
| 文件导入成功 | success | "12 images imported" |
| 文件导入部分失败 | warning | "3 files skipped (unsupported format)" |
| 管线执行完成 | success | "Pipeline executed (1.2s)" |
| 管线执行错误 | error | "Node 'transform' failed: <原因>" |
| 连接断开 | error | "Backend disconnected" |
| 连接恢复 | success | "Backend reconnected" |
| 批处理完成 | info | "Batch completed (12/12 files)" |
```

### 5.4 键盘快捷键系统

| 快捷键 | 操作 | 作用域 |
|--------|------|--------|
| Ctrl+1/2/3 | 切换 Library/Develop/Batch | 全局 |
| Ctrl+B | 折叠/展开 Filmstrip | 全局 |
| Ctrl+\ | 折叠/展开 Panel | 全局 |
| Ctrl+S | 保存管线 | Develop |
| Ctrl+Z / Ctrl+Shift+Z | Undo / Redo | Develop |
| Delete | 删除选中节点/边 | Develop |
| F2 | 重命名节点 | Develop |
| Ctrl+=/-/0 | 预览缩放 +/-/复位 | Develop |
| ← → | 上一张/下一张图片 | Develop |
| F6 / Shift+F6 | 面板焦点循环 | 全局 |

### 5.5 Override 状态流转

```
ContextBar 层级选择 → ParameterPanel 变化:

1. 层级切换: All/Template/Group/Image
   - 高亮选中 Tab (2px brandFg1 底部线)
   - 参数值切换为对应层的值

2. OverrideDot 三态:
   - 空心圆 (inherited): 点击 → 在该层创建覆盖
   - 黄色实心 (override): 右键 → [Edit Expression] [Reset to Inherited]
   - 紫色实心 (expression): 右键 → [Edit Expression] [Clear]

3. ParamSection Badge:
   - "inherited" 灰: 该组所有参数均继承
   - "override" 黄: 该组有参数被覆盖
   - "values vary" 黄: 多文件选择时值不一致
```

### 5.6 加载骨架屏

| 组件 | 骨架样式 |
|------|---------|
| ImageCard | 52×36px 脉冲灰块 + 两行 60% 灰条 |
| PluginCard | 20×20px 灰块 + 60px 灰条 |
| DAG Editor 空画布 | "Drag plugins here" + 脉冲虚线边框 |
| Preview 加载中 | 中央 Spinner + 灰色覆盖 |
| Batch Queue 加载 | 5 行灰条，不同宽度 |

**动画：** `pulse 1.5s ease-in-out infinite`，`--neutralBg3` ⇄ `--neutralBg4`

---

## 6. 设计决策记录

| # | 决策 | 选择 | 备选 | 理由 |
|---|------|------|------|------|
| 1 | 路由方式 | 模式状态驱动 (Zustand) | React Router | 3 模式非 URL 路径，无浏览器导航 |
| 2 | 组件样式 | CSS Modules + CSS 令牌 | Tailwind, styled-components | Fluent 2 令牌体系最佳匹配 |
| 3 | Store/API 关系 | 分离层 | 合并到 Store | API 层可复用、可测试 |
| 4 | DnD 方案 | @dnd-kit | HTML5 DnD API | 更丰富的拖拽反馈和状态管理 |
| 5 | Undo/Redo | zundo 50 步前端历史 | 后端 undo stack | 实时编辑不必要的 invoke |
| 6 | 参数防抖 | 300ms (smart_debounce_ms) | 实时、500ms | 平衡响应速度和 invoke 频率 |
| 7 | 事件路由 | 单一 app_event 通道 | 多个独立事件 | Tauri 2 推荐模式 |
| 8 | 面板自适应 | ResizablePanel 通用组件 | 各面板独立实现 | 统一折叠/展开/拖拽行为 |
| 9 | Store 持久性 | 模式切换保持状态 | 切换时销毁 | 返回时恢复编辑状态 |
| 10 | 骨架屏 | CSS 脉冲 + --neutralBg3/4 | React Loading 库 | 轻量、无额外依赖 |

---

## 7. 实施计划

### 7.1 阶段概览

| 阶段 | 名称 | 任务数 | 估算工时 | 依赖 |
|:----:|------|:------:|:--------:|:----:|
| P0 | 基础设施 | 5 | ~6h | — |
| P1 | 通用组件 | 5 | ~8h | P0 |
| P2 | 框架 + 模式切换 | 5 | ~8h | P1 |
| P3 | 文件管理 | 8 | ~12h | P2 |
| P4 | DAG 管线 | 12 | ~18h | P2 |
| P5 | 参数面板 + 预览 | 9 | ~12h | P2 + P3 |
| P6 | 批处理 | 6 | ~8h | P2 |
| P7 | 收尾 | 4 | ~8h | P3–P6 |
| **总计** | | **54** | **~80h** | |

### 7.2 阶段依赖

```mermaid
flowchart LR
    P0 --> P1 --> P2
    P2 --> P3 & P4 & P6
    P3 --> P5
    P4 --> P5
    P5 --> P6
    P3 & P4 & P5 & P6 --> P7
```

### 7.3 并行策略

| 并行流 | 包含阶段 | 开始条件 |
|--------|---------|---------|
| 流 A: 文件管理 | P3 全部 | P2 完成 |
| 流 B: DAG + 参数 | P4 + P5 | P2 完成 |
| 流 C: 批处理 | P6 全部 | P2 完成 |
| 流 D: 收尾 | P7 全部 | A/B/C 基本完成 |

**单人全栈：** P0→P1→P2→A→B→C→D ≈ 10–12 天
**双人并行：** 人1走A，人2走P2→B→C→D ≈ 7–9 天（P5 后汇合）

### 7.4 关键里程碑

| 里程碑 | 完成条件 | 预计工时 |
|--------|---------|:--------:|
| M1 框架可见 | TitleBar + StatusBar + 三种空模式容器 + 面板可拖拽 | ~22h |
| M2 文件管理可用 | Filmstrip + Gallery + InfoPanel + 评级/标签/分组 | ~34h |
| M3 DAG 编辑可用 | PluginBrowser + DAG Editor + 拖入/连线/保存/加载 | ~52h |
| M4 参数编辑可用 | ParameterPanel + 7种Widget + Override + Preview | ~64h |
| M5 批处理可用 | Queue + Progress + Params + 控制流 | ~72h |
| M6 完整交付 | Settings + 错误处理 + 动画 + E2E | ~80h |

---

## 附录：现有设计文档索引

以下文档是此集成设计的基础，应**先阅读**这些文档获得组件的视觉规格细节：

| # | 文档 | 内容 |
|---|------|------|
| 1 | `2026-07-26-photopipeline-layout-design.md` | 整体布局、三模式结构、CSS 令牌 |
| 2 | `2026-07-26-titlebar-design.md` | TitleBar 44px、ModeSwitch、后端指示器 |
| 3 | `2026-07-26-statusbar-design.md` | StatusBar 36px、三段式、模式标签色 |
| 4 | `2026-07-26-filmstrip-design.md` | ImageCard 三态、GroupChips、FilterBar |
| 5 | `2026-07-26-pluginbrowser-design.md` | 14 插件、PluginCard、类别色标 |
| 6 | `2026-07-26-dag-editor-design.md` | DagNode/DagEdge 规格、MiniMap、工具栏 |
| 7 | `2026-07-26-preview-canvas-design.md` | 顶部栏、棋盘背景、Original/After 对比 |
| 8 | `2026-07-26-parameter-panel-design.md` | ContextBar 4 级、7 种 Widget、OverrideDot |
| 9 | `2026-07-26-settings-dialog-design.md` | 4 Tab 设置、640px 模态框 |
| 10 | `2026-07-26-batch-components-design.md` | 三栏批处理、QueueItem、StatCards、Timeline |
| 11 | `2026-07-26-backend-api-v2-design.md` | 9 域 56 命令、事件系统、错误处理 |
