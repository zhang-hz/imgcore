# 状态管理

本文档定义 imgcore 前端的 7 个 Zustand Store 的接口设计、数据流和跨 Store 交互模式。

## Store 架构总览

```mermaid
graph TB
    subgraph "Zustand 5 Stores"
        APP[useAppStore<br/>全局/路由/会话]
        FLM[useFilmstripStore<br/>文件/缩略图/选择/分组]
        PLG[usePluginStore<br/>插件列表/搜索/分类]
        PLN[usePipelineStore<br/>DAG 节点/边/执行]
        OVR[useOverrideStore<br/>覆盖层级/值/继承]
        BTH[useBatchStore<br/>批处理队列/进度/日志]
        SET[useSettingsStore<br/>设置读写/持久化]
    end
    
    subgraph "跨 Store 通信"
        APP -->|setMode| FLM
        APP -->|setMode| PLN
        APP -->|setMode| BTH
        FLM -->|selectedIds| BTH
        PLN -->|selectedNodeId| OVR
        OVR -->|getEffectiveValue| PLN
        SET -->|settings| PLN
        SET -->|settings| FLM
    end
    
    subgraph "后端通信"
        FLM -->|invoke| CMD["56 Tauri Commands (v2 API)"]
        PLN -->|invoke| CMD
        BTH -->|invoke| CMD
        SET -->|invoke| CMD
        EVT["6 Tauri Events"] --> FLM
        EVT --> PLN
        EVT --> BTH
    end
    
    subgraph "组件订阅"
        FLM -.->|selectedIds| MultiSelectBar
        FLM -.->|filteredFiles| ImageList
        FLM -.->|groups| GroupTree
        PLN -.->|nodes/edges| ReactFlow
        PLN -.->|selectedNode| ParameterPanel
        OVR -.->|overrideState| ParamRow
        BTH -.->|queue/progress| BatchQueueRow
        SET -.->|settings| SettingsDialog
    end
```

### 设计原则

| 原则 | 说明 |
|------|------|
| **领域独立** | 每个 Store 负责一个独立领域, 不互相 import 类型 |
| **单向数据流** | Action → State → Selector → 组件重渲染 |
| **异步封装** | 所有 Tauri invoke 调用封装在 Store Action 内部 |
| **最小选择器** | Selector 粒度精确到字段级, 避免非必要重渲染 |
| **浅比较** | 使用 Zustand `shallow` 中间件进行对象比较 |
| **跨 Store 通信** | Action 中通过 `getState()`/`setState()` 调用其他 Store |

---

## 1. useAppStore — 应用全局状态

### 职责

管理应用模式 (Library/Develop/Batch)、会话信息、插件加载状态和对话框开关。

### 接口定义

```typescript
interface AppState {
  // --- 模式 ---
  /** 当前视图模式 */
  mode: 'library' | 'develop' | 'batch';
  
  // --- 会话 ---
  /** 会话 UUID */
  sessionId: string;
  /** 会话启动时间戳 */
  startedAt: number;
  
  // --- 插件 ---
  /** 插件加载状态 */
  pluginStatus: 'loading' | 'ready' | 'error';
  
  // --- UI ---
  /** 窗口标题 */
  title: string;
  /** 主题 (当前仅 dark) */
  theme: 'dark';
  
  // --- 对话框 ---
  /** 设置对话框是否打开 */
  settingsOpen: boolean;
}

interface AppActions {
  /** 切换视图模式 (同时触发相关 Store 重置) */
  setMode: (mode: AppState['mode']) => void;
  /** 更新插件加载状态 */
  setPluginStatus: (status: AppState['pluginStatus']) => void;
  /** 打开设置对话框 */
  openSettings: () => void;
  /** 关闭设置对话框 */
  closeSettings: () => void;
  /** 初始化会话 */
  initializeSession: () => void;
}
```

### 核心逻辑

```typescript
// stores/useAppStore.ts
export const useAppStore = create<AppState & AppActions>()((set, get) => ({
  mode: 'develop',
  sessionId: crypto.randomUUID(),
  startedAt: Date.now(),
  pluginStatus: 'loading',
  title: 'imgcore',
  theme: 'dark',
  settingsOpen: false,

  setMode: (mode) => {
    set({ mode });
    // 跨 Store 通信: 模式切换时重置相关 Store
    if (mode !== 'develop') {
      usePipelineStore.getState().clearSelection();
    }
    if (mode !== 'batch') {
      useBatchStore.getState().clearQueue();
    }
  },

  setPluginStatus: (status) => set({ pluginStatus: status }),

  openSettings: () => set({ settingsOpen: true }),
  closeSettings: () => set({ settingsOpen: false }),

  initializeSession: () => {
    set({
      sessionId: crypto.randomUUID(),
      startedAt: Date.now(),
    });
  },
}));
```

### 订阅者

| 字段 | 订阅组件 | 用途 |
|------|---------|------|
| `mode` | `App.tsx` | 条件渲染视图 |
| `pluginStatus` | `TitleBar PluginIndicator` | 显示加载状态 |
| `settingsOpen` | `SettingsDialog` | 控制对话框显隐 |

---

## 2. useFilmstripStore — 缩略图面板状态

### 职责

管理文件浏览面板的全部状态: 文件列表、分组、选择、排序、筛选。

### 接口定义

```typescript
interface FilmstripState {
  // --- 文件 ---
  files: FileEntry[];
  groups: FileGroup[];
  
  // --- 选择 ---
  selectedIds: Set<string>;
  activeGroupId: string | null;
  
  // --- 排序/筛选 ---
  sortBy: 'name' | 'date' | 'size';
  sortOrder: 'asc' | 'desc';
  filterQuery: string;
  fileTypeFilter: 'all' | 'raw' | 'jpeg' | 'other';
  
  // --- UI ---
  collapsed: boolean;
  importing: boolean;
  
  // --- 计算属性 (运行时计算, 非持久化) ---
  /** 经过排序和筛选后的文件列表 (computed in selector) */
  readonly filteredFiles: FileEntry[];
  /** 选中文件列表 (computed in selector) */
  readonly selectedFiles: FileEntry[];
  /** 是否多选 */
  readonly isMultiSelect: boolean;
}

interface FilmstripActions {
  /** 从后端获取文件列表 */
  fetchFiles: () => Promise<void>;
  /** 添加新文件 */
  addFiles: (paths: string[]) => Promise<void>;
  /** 移除文件 */
  removeFiles: (ids: string[]) => Promise<void>;
  /** 选择文件 (multi: 是否多选模式) */
  selectFile: (id: string, multi: boolean) => void;
  /** 全选 */
  selectAll: () => void;
  /** 清除选择 */
  clearSelection: () => void;
  /** 设置排序字段 */
  setSortBy: (by: SortBy) => void;
  /** 设置排序方向 */
  setSortOrder: (order: 'asc' | 'desc') => void;
  /** 搜索过滤 */
  setFilterQuery: (q: string) => void;
  /** 文件类型过滤 */
  setFileTypeFilter: (f: FileTypeFilter) => void;
  /** 折叠/展开面板 */
  toggleCollapsed: () => void;
  /** 获取分组 */
  fetchGroups: () => Promise<void>;
  /** 创建新分组 */
  createGroup: (name: string, fileIds: string[]) => Promise<void>;
  /** 删除分组 */
  deleteGroup: (id: string) => Promise<void>;
  /** 设置活跃分组 */
  setActiveGroup: (id: string | null) => void;
}
```

### 数据流

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as ImageCard
    participant Store as useFilmstripStore
    participant Hook as useTauriCommand
    participant Rust as Rust Backend
    
    User->>UI: 点击缩略图
    UI->>Store: selectFile(id, multi)
    Store->>Store: 更新 selectedIds
    
    User->>UI: 拖放文件到面板
    UI->>Store: addFiles(paths)
    Store->>Hook: execute('files.add', {paths})
    Hook->>Rust: invoke
    Rust-->>Hook: FileEntry[]
    Hook-->>Store: 更新 files
    Store-->>UI: 刷新列表
```

### 筛选与排序逻辑

```typescript
// 计算 filteredFiles 的 selector
const useFilteredFiles = () => {
  const files = useFilmstripStore((s) => s.files);
  const sortBy = useFilmstripStore((s) => s.sortBy);
  const sortOrder = useFilmstripStore((s) => s.sortOrder);
  const query = useFilmstripStore((s) => s.filterQuery);
  const typeFilter = useFilmstripStore((s) => s.fileTypeFilter);
  const activeGroup = useFilmstripStore((s) => s.activeGroupId);
  
  return useMemo(() => {
    let result = files;
    
    // 分组过滤
    if (activeGroup) {
      const group = groups.find(g => g.id === activeGroup);
      result = result.filter(f => group?.fileIds.includes(f.id));
    }
    
    // 类型过滤
    if (typeFilter !== 'all') {
      result = result.filter(f => matchFileType(f, typeFilter));
    }
    
    // 搜索过滤
    if (query) {
      const lower = query.toLowerCase();
      result = result.filter(f => f.path.toLowerCase().includes(lower));
    }
    
    // 排序
    result.sort((a, b) => {
      const cmp = sortBy === 'name' ? a.path.localeCompare(b.path)
                : sortBy === 'date' ? a.mtime - b.mtime
                : a.size - b.size;
      return sortOrder === 'asc' ? cmp : -cmp;
    });
    
    return result;
  }, [files, sortBy, sortOrder, query, typeFilter, activeGroup]);
};
```

---

## 3. usePluginStore — 插件列表状态

### 职责

管理后端注册的 10 个内置算子列表、搜索过滤和加载状态。

### 接口定义

```typescript
interface PluginState {
  plugins: OpDescriptor[];
  searchQuery: string;
  loadingStatus: 'loading' | 'ready' | 'error';
  categoryFilter: OpCategory | null;
  
  // 计算属性
  readonly filteredPlugins: OpDescriptor[];
  readonly categories: OpCategory[];
}

interface PluginActions {
  fetchPlugins: () => Promise<void>;
  setSearchQuery: (q: string) => void;
  setCategoryFilter: (cat: OpCategory | null) => void;
}

type OpCategory = 'Input' | 'Output' | 'Filter' | 'Transform' 
                | 'Geometry' | 'Color' | 'Metadata';

interface OpDescriptor {
  id: string;           // "image.exposure"
  display_name: string; // "Exposure"
  category: OpCategory;
  schema_json: object;  // JSON Schema draft-07
}
```

### 10 个内置算子

| ID | 显示名称 | 类别 |
|----|---------|------|
| `image.input` | Image Input | Input |
| `image.output` | File Output | Output |
| `image.exposure` | Exposure | Filter |
| `image.tone_curve` | Tone Curve | Transform |
| `image.levels` | Levels | Transform |
| `image.white_balance` | White Balance | Color |
| `image.contrast` | Contrast/Sat/Vibrance | Filter |
| `image.crop_rotate_flip` | Crop / Rotate / Flip | Geometry |
| `image.metadata` | Metadata | Metadata |
| `image.color_space` | Color Space | Color |

---

## 4. usePipelineStore — DAG 管线状态

### 职责

核心 Store: 管理 DAG 节点、边、选择、执行状态和撤销/重做历史。

### 接口定义

```typescript
interface PipelineState {
  // --- DAG ---
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  
  // --- 选择 ---
  selectedNodeIds: string[];
  selectedEdgeIds: string[];
  
  // --- 执行 ---
  executionState: 'idle' | 'computing' | 'done' | 'error';
  executionTimeMs: number;
  
  // --- 撤销 ---
  canUndo: boolean;
  canRedo: boolean;
  
  // --- 拖放暂存 ---
  dragData: { pluginId: string } | null;
  
  // --- 计算属性 ---
  readonly selectedNodes: PipelineNode[];
  readonly selectedNode: PipelineNode | null;
}

interface PipelineActions {
  setNodes: (nodes: PipelineNode[]) => void;
  setEdges: (edges: PipelineEdge[]) => void;
  addNode: (op: OpDescriptor, position: { x: number; y: number }) => void;
  removeNode: (id: string) => void;
  connectNodes: (src: string, srcPort: string, dst: string, dstPort: string) => void;
  disconnectNodes: (src: string, dst: string) => void;
  selectNodes: (ids: string[]) => void;
  selectEdges: (ids: string[]) => void;
  clearSelection: () => void;
  setExecutionState: (state: ExecutionState) => void;
  undo: () => void;
  redo: () => void;
  autoLayout: () => void;
  setDragData: (data: { pluginId: string } | null) => void;
  toggleNodeEnabled: (id: string) => void;
  updateParam: (nodeId: string, key: string, value: unknown) => void;
  markDirty: () => void;
}

interface PipelineNode {
  id: string;
  type: string;       // 固定 "dagNode"
  position: { x: number; y: number };
  data: DagNodeData;
}

interface PipelineEdge {
  id: string;
  source: string;
  target: string;
  sourceHandle: string;
  targetHandle: string;
  type: string;       // 固定 "dagEdge"
  data: DagEdgeData;
}
```

### 撤销/重做实现

```typescript
// 使用 Zustand 的 temporal middleware 实现撤销
import { temporal } from 'zundo';

const usePipelineStore = create<PipelineState & PipelineActions>()(
  temporal(
    (set, get) => ({
      // ... actions
    }),
    {
      // 只追踪 nodes 和 edges 的变化
      partialize: (state) => ({
        nodes: state.nodes,
        edges: state.edges,
      }),
      // 最多保存 50 步历史
      limit: 50,
    }
  )
);
```

| 操作 | 是否触发撤销快照 | 说明 |
|------|----------------|------|
| addNode | 是 | 添加节点 |
| removeNode | 是 | 删除节点 |
| connectNodes | 是 | 连接节点 |
| disconnectNodes | 是 | 断开连线 |
| moveNode (drag) | 否 | 拖拽位置, 视为临时 |
| selectNodes | 否 | 选择不改变数据 |
| updateParam | 是 | 参数变化 |

### ReactFlow 集成

```typescript
// usePipelineStore 提供 ReactFlow 兼容的 onNodesChange / onEdgesChange
import { applyNodeChanges, applyEdgeChanges, type OnNodesChange, type OnEdgesChange } from '@xyflow/react';

const onNodesChange: OnNodesChange = useCallback(
  (changes) => {
    set({ nodes: applyNodeChanges(changes, get().nodes) });
  },
  []
);

const onEdgesChange: OnEdgesChange = useCallback(
  (changes) => {
    set({ edges: applyEdgeChanges(changes, get().edges) });
  },
  []
);
```

---

## 5. useOverrideStore — 四级覆盖系统

### 职责

管理 4 级覆盖层级的参数值、继承链计算和覆盖状态查询。

### 接口定义

```typescript
type OverrideLevel = 'template' | 'group' | 'image' | 'manual';
type ParamEditMode = 'inherited' | 'overridden' | 'expression';

interface OverrideState {
  // --- 层级 ---
  activeLevel: OverrideLevel;
  
  // --- 覆盖数据 ---
  // key: `${nodeId}:${paramKey}`
  overrides: Record<string, OverrideEntry>;
}

interface OverrideEntry {
  level: OverrideLevel;
  value: unknown;
  expression?: string;
}

interface OverrideActions {
  setActiveLevel: (level: OverrideLevel) => void;
  setOverride: (nodeId: string, paramKey: string, value: unknown) => void;
  setExpression: (nodeId: string, paramKey: string, expr: string) => void;
  clearOverride: (nodeId: string, paramKey: string) => void;
  clearAllOverrides: (level?: OverrideLevel) => void;
  getEffectiveValue: (nodeId: string, paramKey: string) => unknown;
  getOverrideState: (nodeId: string, paramKey: string) => {
    mode: ParamEditMode;
    effectiveValue: unknown;
    inheritedFrom: OverrideLevel | null;
  };
}
```

### 继承链计算

```typescript
const LEVEL_PRIORITY: OverrideLevel[] = ['manual', 'image', 'group', 'template'];

getEffectiveValue: (nodeId: string, paramKey: string) => {
  const key = `${nodeId}:${paramKey}`;
  const overrides = get().overrides;
  
  // 按优先级从高到低遍历层级
  for (const level of LEVEL_PRIORITY) {
    const entry = overrides[`${key}:${level}`];
    if (entry) {
      return entry.expression 
        ? evaluateExpression(entry.expression)
        : entry.value;
    }
  }
  
  // 无覆盖, 返回模板默认值
  return getDefaultValue(nodeId, paramKey);
}
```

详细设计见 [四级覆盖](./override) 章节。

---

## 6. useBatchStore — 批量处理状态

### 职责

管理批处理队列、执行进度、日志和输出设置。

### 接口定义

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
}

interface BatchActions {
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
  progress: number;       // 0-100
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

### 事件驱动更新

```typescript
// 在 BatchView 组件中监听事件
function BatchView() {
  const updateProgress = useBatchStore((s) => s.updateProgress);
  const addLog = useBatchStore((s) => s.addLog);
  
  // 监听批处理进度事件
  useTauriEvent<BatchProgress>('batch_progress', (payload) => {
    updateProgress(payload);
  });
  
  // 监听错误日志事件
  useTauriEvent<LogEntry>('log_error', (payload) => {
    addLog(payload);
  });
  
  return (
    <SplitPane direction="vertical">
      <BatchQueue />
      <BatchProgress />
    </SplitPane>
  );
}
```

---

## 7. useSettingsStore — 应用设置

### 职责

管理应用设置, 支持读取/写入/重置/脏标记。

### 接口定义

```typescript
interface SettingsState {
  settings: Settings;
  loading: boolean;
  dirty: boolean;       // 是否有未保存更改
}

interface SettingsActions {
  fetchSettings: () => Promise<void>;
  updateSettings: (patch: Partial<Settings>) => void;
  saveSettings: () => Promise<void>;
  resetToDefaults: () => Promise<void>;
}

interface Settings {
  gps_provider: 'none' | 'gaode' | 'baidu' | 'google';
  gps_api_keys: Record<string, string>;
  smart_debounce_ms: number;       // default 100
  thumbnail_cache_mb: number;      // default 100
  raw_engine: 'libraw_rs' | 'libraw';
  default_output_format: string;
  default_output_dir: string | null;
  default_jxl_effort: number;      // 7
  default_jxl_distance: number;    // 1.0
  default_avif_quality: number;    // 90
  default_heif_quality: number;    // 90
}
```

### 保存确认模式

```typescript
saveSettings: async () => {
  const settings = get().settings;
  await invoke('set_settings', { value: settings });
  set({ dirty: false });
  // 部分设置变更可能需要重启
  const requiresRestart = detectRestartRequired(settings);
  if (requiresRestart) {
    // 通知用户重启
  }
},

updateSettings: (patch) => {
  set((state) => ({
    settings: { ...state.settings, ...patch },
    dirty: true,
  }));
},
```

---

## 跨 Store 交互协议

| 触发场景 | 源 Store | 目标 Store | 交互方式 |
|----------|----------|-----------|----------|
| 模式切换 | `useAppStore.setMode` | 多个 Store | Action 中调用目标 Store 的 reset 方法 |
| 文件选择 → DAG 加载 | `useFilmstripStore.selectFile` | `usePipelineStore` | Action 中调用 `usePipelineStore.getState().loadGraph()` |
| DAG 节点选中 → 参数面板 | `usePipelineStore.selectNodes` | `useOverrideStore` | 组件层 `useEffect` 派生: 当选中的节点变化时更新 OverrideStore |
| 参数编辑 → 覆盖记录 | `useOverrideStore.setOverride` | `usePipelineStore` | Action 中调用 `usePipelineStore.getState().markDirty()` |
| 批处理完成 → 刷新 | event → `useBatchStore` | `useFilmstripStore` | 事件处理函数中调用 `useFilmstripStore.getState().fetchFiles()` |
| 设置保存 | `useSettingsStore.saveSettings` | `useAppStore` | 设置保存后标记脏状态 |

```typescript
// 跨 Store 通信示例: 文件选择后加载管线
addFiles: async (paths) => {
  const result = await invoke<FileEntry[]>('add_files', { paths });
  set((state) => ({
    files: [...state.files, ...result],
    selectedIds: new Set(result.map(f => f.id)),
  }));
  // 跨 Store: 通知 PipelineStore 加载第一个文件的管线
  if (result.length > 0) {
    usePipelineStore.getState().loadGraph(result[0].id);
  }
},
```

## 性能优化策略

### Selector 粒度控制

```typescript
// 错误: 每次 files 变化都重渲染, 即使 ImageCard 只关心 file.id
const ImageCard = ({ id }: { id: string }) => {
  const file = useFilmstripStore((s) => s.files.find(f => f.id === id));
  return <div>{file.path}</div>;
};

// 正确: 精确选择器, 只订阅需要的字段
const ImageCard = ({ id }: { id: string }) => {
  const path = useFilmstripStore((s) => s.files.find(f => f.id === id)?.path);
  const selected = useFilmstripStore((s) => s.selectedIds.has(id));
  return <div className={selected ? 'selected' : ''}>{path}</div>;
};
```

### shallow 比较

```typescript
import { shallow } from 'zustand/shallow';

// 对象类型选择器需使用 shallow 避免非必要重渲染
const { sortBy, sortOrder } = useFilmstripStore(
  (s) => ({ sortBy: s.sortBy, sortOrder: s.sortOrder }),
  shallow
);
```

### Tauri 命令 Loading 态

```typescript
// useTauriCommand hook 自动管理 loading/error 状态
function FileList() {
  const { data: files, loading, error } = useTauriCommand<FileEntry[]>('list_files', {}, { immediate: true });
  
  if (loading) return <Spinner />;
  if (error) return <ErrorState message={error} />;
  return files.map(f => <FileCard key={f.id} file={f} />);
}
```

---

## 初始化流程

```mermaid
sequenceDiagram
    participant App as App.tsx
    participant AppStore as useAppStore
    participant FlmStore as useFilmstripStore
    participant PlgStore as usePluginStore
    participant PlnStore as usePipelineStore
    participant SetStore as useSettingsStore
    
    App->>AppStore: initializeSession()
    AppStore->>AppStore: 生成 sessionId
    
    App->>PlgStore: fetchPlugins()
    PlgStore->>Backend: invoke('list_plugins')
    Backend-->>PlgStore: OpDescriptor[]
    
    App->>FlmStore: fetchFiles()
    FlmStore->>Backend: invoke('list_files')
    Backend-->>FlmStore: FileEntry[]
    
    App->>FlmStore: fetchGroups()
    FlmStore->>Backend: invoke('list_groups')
    Backend-->>FlmStore: FileGroup[]
    
    App->>SetStore: fetchSettings()
    SetStore->>Backend: invoke('get_settings')
    Backend-->>SetStore: Settings
    
    AppStore->>AppStore: setPluginStatus('ready')
    
    Note over App: 初始渲染完成, 显示 DevelopView
```

所有 7 个 Store 的初始化在 `App.tsx` 的 `useEffect` 中并行触发, 不阻塞首次渲染。初始状态为默认空值, 数据到达后自动触发重渲染。
