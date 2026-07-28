# 系统性修复 Phase 2 设计规格 — Store 状态层

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-28
> **基于**: `docs/superpowers/reviews/02-frontend-stores.md`

---

## 1. 范围与目标

### 1.1 范围

修复 8 个 Zustand Store 中的逻辑错误、类型不安全、资源泄漏、状态不一致问题。

| 子模块 | 修复项数 | 涉及 High | 涉及 Medium |
|--------|---------|:---------:|:-----------:|
| useSettingsStore | 2 项 | 1 | 1 |
| useFilmstripStore | 2 项 | 1 | 1 |
| usePipelineStore | 4 项 | 2 | 1 |
| useBatchStore | 2 项 | 1 | 1 |
| useAppStore | 2 项 | — | 1 |
| usePluginStore | 1 项 | — | 1 |
| useOverrideStore | 2 项 | — | 1 |
| useToastStore | 1 项 | — | 1 |

### 1.2 目标

- Settings 数据往返不再损坏（消除 H1）
- Object URL 不再泄漏（消除 H2）
- V2 pipeline 编辑正确标记脏状态（消除 H3）
- V2 覆盖系统重置正确覆盖全部层级
- 批量进度事件不产生重复条目
- 多选反选时 selectedFileId 不指向已移除文件
- 插件按分类过滤正确工作
- 所有 Store 操作带适当的错误处理

### 1.3 不在范围内

- 后端/API 层 → Phase 1
- 组件渲染层 → Phase 3
- 测试/CI → Phase 4
- V1/V2 双状态清理 → 后续归纳

---

## 2. 修改清单

| # | 改动 | 文件 | 严重度 | 类型 |
|---|------|------|--------|------|
| P2-1 | Settings 类型系统重写：统一为单一接口，消除 camelCase/snake_case 强转 | `types/settings.ts`, `api/settings.ts`, `stores/useSettingsStore.ts` | High | 类型安全 |
| P2-2 | useFilmstripStore 添加 URL.revokeObjectURL 清理机制 | `stores/useFilmstripStore.ts` | High | 资源泄漏 |
| P2-3 | usePipelineStore V2 操作（addOpNode 等）调 markDirty() | `stores/usePipelineStore.ts` | High | 状态管理 |
| P2-4 | usePipelineStore saveGraph 保留原始 created_at | `stores/usePipelineStore.ts` | Medium | 状态管理 |
| P2-5 | useBatchStore onBatchProgress 按 current_file 去重 | `stores/useBatchStore.ts` | High | 逻辑错误 |
| P2-6 | useAppStore selectFile 反选时清除 selectedFileId | `stores/useAppStore.ts` | Medium | 逻辑错误 |
| P2-7 | usePluginStore filteredPlugins 加入 selectedCategory 过滤 | `stores/usePluginStore.ts` | Medium | 逻辑错误 |
| P2-8 | useOverrideStore clearAllOverrides 同时清理 V2 覆盖 | `stores/useOverrideStore.ts` | Medium | 逻辑错误 |
| P2-9 | useOverrideStore getOverrideStatus 删除永不返回的 'expression' | `stores/useOverrideStore.ts` | Low | 类型清理 |
| P2-10 | useToastStore 定时器使用函数式 set 修复闭包 | `stores/useToastStore.ts` | Low | 内存/正确性 |
| P2-11 | useBatchStore createJob ID 冲突（时间戳无随机后缀） | `stores/useBatchStore.ts` | Low | 逻辑错误 |
| P2-12 | useAppStore loadFiles 同时刷新 groups | `stores/useAppStore.ts` | Low | 状态一致 |
| P2-13 | usePipelineStore loadGraph/saveGraph 成功调 markClean() | `stores/usePipelineStore.ts` | Low | 状态管理 |
| P2-14 | useAppStore addFiles 添加 ID 去重 | `stores/useAppStore.ts` | Low | 逻辑错误 |

---

## 3. 详细修复设计

### 3.1 P2-1: Settings 类型统一

**问题**：`types/settings.ts` 中 `AppSettings`（camelCase）和 `api/settings.ts` 中 `Settings`（snake_case）两个接口通过 `as unknown as` 强转互转。字段名完全不对应。

```
后端 → settings.get() → { preview_cache_mb: 500, worker_threads: 4 }
   ↓ cast as Partial<AppSettings> ← 字段名不对应，数据静默丢弃
前端 → { thumbnailCacheMb: undefined, rawEngine: undefined }
```

**修复方案**：

```typescript
// api/settings.ts — 删除原有的 Settings 接口，改为字段映射函数
interface RawSettings {
  preview_cache_mb: number;
  worker_threads: number;
  // ... 后端实际返回的 snake_case 字段
}

interface FrontendSettings {
  thumbnailCacheMb: number;
  workerThreads: number;
  // ... 前端使用的 camelCase 字段
}

// 映射函数
function toFrontend(raw: RawSettings): FrontendSettings {
  return {
    thumbnailCacheMb: raw.preview_cache_mb,
    workerThreads: raw.worker_threads,
    // ...
  };
}
function toBackend(frontend: FrontendSettings): RawSettings {
  return {
    preview_cache_mb: frontend.thumbnailCacheMb,
    worker_threads: frontend.workerThreads,
    // ...
  };
}
```

```typescript
// stores/useSettingsStore.ts — 删除所有 as unknown as 转型
loadSettings: async () => {
  const raw = await settingsApi.get();
  const settings = toFrontend(raw);
  set({ settings, isDirty: false });
},
saveSettings: async () => {
  const { settings } = get();
  if (!settings) return;
  const raw = toBackend(settings);
  await settingsApi.set(raw);
  set({ isDirty: false });
},
```

**影响文件**：
- `frontend/src/api/settings.ts` — 替换 Settings 接口为 RawSettings + FrontendSettings + 映射函数
- `frontend/src/stores/useSettingsStore.ts` — 删除 4 处 `as unknown as` 转型
- `frontend/src/types/settings.ts` — 统一接口定义

### 3.2 P2-2: Object URL 泄漏

**问题**：`useFilmstripStore.loadThumbnails` 调用 `URL.createObjectURL(new Blob([images[i]]))` 创建 blob URL，但 `URL.revokeObjectURL` 从未被调用。

```typescript
// 当前代码 — 每次调用泄漏 blob 引用
loadThumbnails: async (ids, size) => {
  const images = await filesApi.thumbnails(ids, size);
  const entries = new Map(get().thumbnailEntries);
  ids.forEach((id, i) => {
    entries.set(id, { file_id: id, size, image_url: URL.createObjectURL(new Blob([images[i]])) });
    // ↑ 旧 URL 从未释放
  });
  set({ thumbnailEntries: entries });
}
```

**修复**：

```typescript
loadThumbnails: async (ids, size) => {
  // Phase 1 改造后 thumbnails 返回 JSON {file_id, image_url}[]
  const images = await filesApi.thumbnails(ids, size);
  
  // 清理新加载 IDs 的旧 URL
  const oldEntries = get().thumbnailEntries;
  for (const id of ids) {
    const old = oldEntries.get(id);
    if (old?.image_url?.startsWith?.('blob:')) {
      URL.revokeObjectURL(old.image_url);
    }
  }
  
  // 创建新条目
  const entries = new Map(oldEntries);
  ids.forEach((id, i) => {
    entries.set(id, { file_id: id, size, image_url: images[i]?.image_url ?? '' });
  });
  set({ thumbnailEntries: entries });
}
```

**影响文件**：`frontend/src/stores/useFilmstripStore.ts`

### 3.3 P2-3: V2 操作脏状态标记

**问题**：7 个 V2 pipeline 操作修改状态后不调 `markDirty()`。

| 操作 | 所在方法 | 行号 |
|------|---------|------|
| addOpNode | `usePipelineStore.ts` | 210 |
| renameNodeV2 | `usePipelineStore.ts` | 215 |
| duplicateNode | `usePipelineStore.ts` | 234 |
| toggleNode | `usePipelineStore.ts` | 242 |
| connectNodes | `usePipelineStore.ts` | 251 |
| disconnectNodes | `usePipelineStore.ts` | 268 |
| setNodeParams | `usePipelineStore.ts` | 273 |

**修复**：每个方法末尾追加 `markDirty()`。

```typescript
addOpNode: async (opId, pos) => {
  const node = await pipelineApi.addNode(opId, pos);
  set((s) => { s.nodes.push(node); });
  markDirty();  // ← 新增
},
```

**影响文件**：`frontend/src/stores/usePipelineStore.ts`（7 处修改）

### 3.4 P2-4: created_at 保留

**问题**：`saveGraph` 每次创建全新 `metadata`，重置 `created_at`。

```typescript
// 当前
const graph = {
  nodes: _get().nodes,
  edges: _get().edges,
  metadata: {
    name: _get().pipelineName,
    created_at: Date.now(),      // ← 每次重置
    modified_at: Date.now(),
    version: 1,
  },
};
```

**修复**：

```typescript
saveGraph: async () => {
  const current = _get();
  const existingCreatedAt = current.pipelineCreatedAt ?? Date.now();
  const graph = {
    nodes: current.nodes,
    edges: current.edges,
    metadata: {
      name: current.pipelineName,
      created_at: existingCreatedAt,
      modified_at: Date.now(),
      version: 1,
    },
  };
  await pipelineApi.setGraph(graph);
  set({ pipelineCreatedAt: existingCreatedAt });  // 持久化
  markClean();
},
```

**影响文件**：`frontend/src/stores/usePipelineStore.ts`（新增 `pipelineCreatedAt` 状态 + `saveGraph` 修改）

### 3.5 P2-5: Batch 进度去重

**问题**：快速连续 `onBatchProgress` 事件为同一 `current_file` 创建多个条目。

```typescript
// 当前 — 每次 event 都 push
if (payload.current_file) {
  const existing = s.queue.find((i) => i.file_name === payload.current_file);
  if (!existing) {
    s.queue.push({ file_id: `batch_${Date.now()}_${s.queue.length}`, ... });
  }
}
```

**修复**：用 `file_name` 而不是合成 ID 作为去重键，同时检查状态中已存在的条目：

```typescript
if (payload.current_file) {
  // 使用 Set 追踪已见过的文件名
  const seen = new Set(s.queue.map(i => i.file_name));
  if (!seen.has(payload.current_file)) {
    s.queue.push({
      file_id: payload.current_file,  // 使用实际文件名而非合成 ID
      file_name: payload.current_file,
      status: 'processing',
      progress: 0,
    });
  }
}
```

**影响文件**：`frontend/src/stores/useBatchStore.ts`

### 3.6 P2-6: 多选反选 selectedFileId

**问题**：反选时 `selectedFileId` 仍指向已移除的 ID。

```typescript
// 当前 — 反选后 selectedFileId 指向已移除的 ID
selectFile: (id, multi = false) => {
  set((s) => {
    if (multi) {
      const next = new Set(s.selectedFileIds);
      const wasPresent = next.has(id);
      if (wasPresent) next.delete(id); else next.add(id);
      return {
        selectedFileIds: next,
        selectedFileId: id,  // ← 即使文件被反选，id 仍是最后操作的 ID
      };
    }
    // ...
  });
},
```

**修复**：

```typescript
selectFile: (id, multi = false) => {
  set((s) => {
    if (multi) {
      const next = new Set(s.selectedFileIds);
      const wasPresent = next.has(id);
      if (wasPresent) next.delete(id); else next.add(id);
      return {
        selectedFileIds: next,
        selectedFileId: wasPresent ? (next.values().next().value ?? null) : id,
        // ↑ 反选时指向下一个选中文件；无选中时 null
      };
    }
    // ...
  });
},
```

**影响文件**：`frontend/src/stores/useAppStore.ts`

### 3.7 P2-7: 插件分类过滤

**问题**：`filteredPlugins` 不按 `selectedCategory` 过滤。

**修复**：

```typescript
// usePluginStore.ts — V2 计算属性
get filteredPlugins(): OperatorDescriptor[] {
  let result = get().plugins;
  const cat = get().selectedCategory;
  const query = get().searchQuery;
  if (cat) result = result.filter(p => p.category === cat);
  if (query) {
    const q = query.toLowerCase();
    result = result.filter(p =>
      p.display_name.toLowerCase().includes(q) ||
      p.id.toLowerCase().includes(q)
    );
  }
  return result;
},
```

注意：Zustand 不原生支持 computed/getter，需要改为在 `setSearch`/`selectPlugin`/`setCategories`/`loadPlugins` 等触发重算的动作中显式更新 `filteredPlugins`。

**影响文件**：`frontend/src/stores/usePluginStore.ts`

### 3.8 P2-8: clearAllOverrides V2 覆盖

```typescript
// 当前 — 只清 V1
clearAllOverrides: () => set((s) => { s.images = {}; }),

// 修复 — 同时清 V1 和 V2
clearAllOverrides: () => set((s) => {
  s.images = {};
  s.overrides = { all: {}, template: {}, group: {}, image: {} };
}),
```

### 3.9 P2-9: getOverrideStatus 类型清理

```typescript
// 返回类型从 'inherited' | 'override' | 'expression'
// 改为 'inherited' | 'override'（删除永不返回的 'expression'）
getOverrideStatus: (nodeId, key): 'inherited' | 'override' => { ... }
```

### 3.10 P2-10: Toast 闭包陷阱

```typescript
// 当前 — 捕获外部词法作用域的 s
const timer = setTimeout(() => {
  set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
  //     ↑ 这里的 s 是调度时的快照，不是最新状态
}, duration);

// 修复 — 使用函数式 set
const timer = setTimeout(() => {
  set((state) => ({ toasts: state.toasts.filter(t => t.id !== id) }));
}, duration);
```

### 3.11 P2-11: Batch ID 冲突

```typescript
// 当前
const id = `batch_${Date.now()}`;

// 修复 — 添加随机后缀
const id = `batch_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
```

### 3.12 P2-12: loadFiles 刷新 groups

```typescript
loadFiles: async () => {
  try {
    const files = await filesApi.list();
    set({ files, library: files });
    // 新增：同步刷新分组
    try {
      const groups = await groupsApi.list();
      set({ groups });
    } catch {
      // groups 非关键，静默失败
    }
  } catch (e) {
    console.warn('Failed to load files:', e);
  }
},
```

### 3.13 P2-13: loadGraph/saveGraph markClean

```typescript
// loadGraph 成功末尾
loadGraph: async () => {
  try {
    const graph = await pipelineApi.getGraph();
    set((s) => {
      s.nodes = graph.nodes;
      s.edges = graph.edges;
      if (graph.metadata?.name) s.pipelineName = graph.metadata.name;
    });
    markClean();  // ← 新增
  } catch {
    console.warn('No saved pipeline found, starting fresh');
  }
},

// saveGraph 成功末尾
saveGraph: async () => {
  try {
    // ... 保存逻辑 ...
    await pipelineApi.setGraph(graph);
    markClean();  // ← 新增
  } catch (e) {
    console.error('Failed to save graph:', e);
    throw e;
  }
},
```

### 3.14 P2-14: addFiles 去重

```typescript
addFiles: (files) =>
  set((s) => {
    const existing = new Set(s.files.map(f => f.id));
    const unique = files.filter(f => !existing.has(f.id));
    return {
      library: [...s.library, ...unique],
      files: [...s.files, ...unique],
    };
  }),
```

---

## 4. 验收标准

| # | 标准 | 验证方式 |
|---|------|---------|
| 1 | Settings 保存后 reload 值与保存前一致 | 手动测试 |
| 2 | 连续加载缩略图不产生内存泄漏（DevTools Memory 检查） | 性能检查 |
| 3 | V2 pipeline 操作后 isDirty 为 true | 自动测试 |
| 4 | 快速 batch 进度事件不产生重复队列条目 | 自动测试 |
| 5 | Ctrl+Click 反选文件后 selectedFileId 不指向已移除文件 | 自动测试 |
| 6 | 点击插件分类标签后只显示该分类插件 | 手动测试 |
| 7 | 重置覆盖同时清除 V1 和 V2 状态 | 自动测试 |
| 8 | addFiles 两次添加同文件不产生重复 | 自动测试 |
| 9 | npx tsc --noEmit 通过 | 编译 |
| 10 | npx vitest run 通过 | 测试 |
