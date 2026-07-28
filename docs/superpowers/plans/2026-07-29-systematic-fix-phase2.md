# 系统性修复 Phase 2 实现计划 — Store 状态层

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix 8 Zustand stores — type safety, resource leaks, dirty marking, logic bugs.

**Architecture:** 6 independent tasks touching 7 store files and their API/types dependencies. Each fix is scoped to a single store except Task 6 which bundles 3 small store fixes.

**Tech Stack:** TypeScript, Zustand 5, immer middleware, subscribeWithSelector

**Prerequisite:** Phase 1 must be complete (backend PersistedNode + event types fixed).

---
## 修改文件总览

| # | 文件 | 操作 | 任务 |
|---|------|------|:----:|
| 1 | `frontend/src/types/settings.ts` | 修改 | T1 |
| 2 | `frontend/src/api/settings.ts` | 修改 | T1 |
| 3 | `frontend/src/stores/useSettingsStore.ts` | 修改 | T1 |
| 4 | `frontend/src/stores/useFilmstripStore.ts` | 修改 | T2 |
| 5 | `frontend/src/stores/usePipelineStore.ts` | 修改 | T3 |
| 6 | `frontend/src/stores/useBatchStore.ts` | 修改 | T4 |
| 7 | `frontend/src/stores/useAppStore.ts` | 修改 | T5 |
| 8 | `frontend/src/stores/usePluginStore.ts` | 修改 | T6 |
| 9 | `frontend/src/stores/useOverrideStore.ts` | 修改 | T6 |
| 10 | `frontend/src/stores/useToastStore.ts` | 修改 | T6 |

---

### Task 1: Settings 类型系统重写

**Files:**
- Modify: `frontend/src/types/settings.ts`
- Modify: `frontend/src/api/settings.ts`
- Modify: `frontend/src/stores/useSettingsStore.ts`

**Interfaces:**
- Consumes: Rust backend `Settings` struct (`crates/imgcore-state/src/settings.rs`) with snake_case fields: `gps_provider`, `smart_debounce_ms`, `thumbnail_cache_mb`, `raw_engine`, etc.
- Produces: `RawSettings` (snake_case, matches backend) + `AppSettings` (camelCase, for UI) + bidirectional mapping functions

**Context:** The backend Settings struct uses snake_case fields. The frontend `AppSettings` uses camelCase. The `api/settings.ts` has a third `Settings` interface that partially overlaps both. Currently, `as unknown as` casts bridge them, silently corrupting data.

- [ ] **Step 1: Read current types/settings.ts + api/settings.ts**

```bash
cat frontend/src/types/settings.ts
cat frontend/src/api/settings.ts
```

- [ ] **Step 2: Rewrite api/settings.ts — replace `Settings` with `RawSettings` + mapping**

```typescript
// frontend/src/api/settings.ts
import { api } from './client';
import type { AppSettings } from '../types/settings';

// Backend's snake_case format (mirrors crates/imgcore-state/src/settings.rs)
export interface RawSettings {
  gps_provider: string;
  gps_api_keys: Record<string, string>;
  smart_debounce_ms: number;
  thumbnail_cache_mb: number;
  raw_engine: string;
  default_output_format: string;
  default_output_dir: string | null;
  default_jxl_effort: number;
  default_jxl_distance: number;
  default_avif_quality: number;
  default_heif_quality: number;
  theme: string | null;
  language: string | null;
  preview_cache_mb: number | null;
  auto_clear_cache: boolean | null;
  worker_threads: number | null;
  gpu_acceleration: boolean | null;
  default_jpeg_quality: number | null;
  plugin_directory: string | null;
  log_level: string | null;
  max_log_size_mb: number | null;
}

// Bidirectional mapping
export function toFrontend(raw: RawSettings): AppSettings {
  return {
    gpsProvider: raw.gps_provider as AppSettings['gpsProvider'],
    gpsApiKeys: raw.gps_api_keys,
    smartDebounceMs: raw.smart_debounce_ms,
    thumbnailCacheMb: raw.thumbnail_cache_mb,
    rawEngine: raw.raw_engine as AppSettings['rawEngine'],
    defaultOutputFormat: raw.default_output_format as AppSettings['defaultOutputFormat'],
    defaultOutputDir: raw.default_output_dir ?? '',
    defaultJxlEffort: raw.default_jxl_effort,
    defaultJxlDistance: raw.default_jxl_distance,
    defaultAvifQuality: raw.default_avif_quality,
    defaultHeifQuality: raw.default_heif_quality,
    themeMode: (raw.theme ?? 'dark') as AppSettings['themeMode'],
    language: (raw.language ?? 'en') as AppSettings['language'],
  };
}

export function toBackend(settings: AppSettings): RawSettings {
  return {
    gps_provider: settings.gpsProvider,
    gps_api_keys: settings.gpsApiKeys,
    smart_debounce_ms: settings.smartDebounceMs,
    thumbnail_cache_mb: settings.thumbnailCacheMb,
    raw_engine: settings.rawEngine,
    default_output_format: settings.defaultOutputFormat,
    default_output_dir: settings.defaultOutputDir || null,
    default_jxl_effort: settings.defaultJxlEffort,
    default_jxl_distance: settings.defaultJxlDistance,
    default_avif_quality: settings.defaultAvifQuality,
    default_heif_quality: settings.defaultHeifQuality,
    theme: settings.themeMode,
    language: settings.language,
    preview_cache_mb: null,
    auto_clear_cache: null,
    worker_threads: null,
    gpu_acceleration: null,
    default_jpeg_quality: null,
    plugin_directory: null,
    log_level: null,
    max_log_size_mb: null,
  };
}

export const settingsApi = {
  get: () => api.invoke<RawSettings>('settings.get'),
  set: (value: RawSettings) => api.invoke<void>('settings.set', { value }),
};
```

- [ ] **Step 3: Rewrite useSettingsStore — delete as unknown as casts**

```typescript
// frontend/src/stores/useSettingsStore.ts
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { AppSettings } from '../types/settings';
import { DefaultSettings } from '../types/settings';
import { settingsApi, toFrontend, toBackend } from '../api/settings';

export interface SettingsState {
  settings: AppSettings;
  isDirty: boolean;
  activeTab: 'general' | 'backend' | 'output' | 'advanced';
  isLoading: boolean;

  loadSettings: () => Promise<void>;
  saveSettings: () => Promise<void>;
  updateSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => void;
  resetSettings: () => void;
  setActiveTab: (tab: string) => void;
  onSettingsChanged: () => void;
}

export const useSettingsStore = create<SettingsState>()(
  subscribeWithSelector((set, get) => ({
    settings: { ...DefaultSettings },
    isDirty: false,
    activeTab: 'general',
    isLoading: false,

    loadSettings: async () => {
      set({ isLoading: true });
      try {
        const raw = await settingsApi.get();
        const settings = toFrontend(raw);
        set({ settings, isDirty: false });
      } catch (e) {
        console.warn('Failed to load settings from backend, using defaults:', e);
      } finally {
        set({ isLoading: false });
      }
    },

    saveSettings: async () => {
      try {
        const { settings } = get();
        const raw = toBackend(settings);
        await settingsApi.set(raw);
        set({ isDirty: false });
      } catch (e) {
        console.error('Failed to save settings:', e);
        throw e;
      }
    },

    updateSetting: (key, value) =>
      set((s) => ({
        settings: { ...s.settings, [key]: value },
        isDirty: true,
      })),

    resetSettings: () => {
      set({ settings: { ...DefaultSettings }, isDirty: true });
    },

    setActiveTab: (tab) => set({ activeTab: tab as SettingsState['activeTab'] }),

    onSettingsChanged: () => {
      get().loadSettings();
    },
  })),
);
```

- [ ] **Step 4: Verify TypeScript compilation**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/types/settings.ts frontend/src/api/settings.ts frontend/src/stores/useSettingsStore.ts
git commit -m "fix(store): rewrite Settings type system with proper mapping functions"
```

---

### Task 2: useFilmstripStore — Object URL 泄漏修复

**Files:**
- Modify: `frontend/src/stores/useFilmstripStore.ts`

- [ ] **Step 1: Read current loadThumbnails implementation**

```bash
grep -n "loadThumbnails\|revokeObjectURL\|createObjectURL" frontend/src/stores/useFilmstripStore.ts
```

- [ ] **Step 2: Update loadThumbnails to clean up old blob URLs + use JSON response**

```typescript
// In useFilmstripStore.ts
loadThumbnails: async (ids, size) => {
  try {
    // Phase 1: thumbnails returns JSON {file_id, image_url}[]
    const images = await filesApi.thumbnails(ids, size);
    const entries = new Map(get().thumbnailEntries);

    // Revoke old blob URLs for these IDs
    for (const id of ids) {
      const old = entries.get(id);
      if (old?.image_url?.startsWith?.('blob:')) {
        URL.revokeObjectURL(old.image_url);
      }
    }

    // Populate new entries from JSON response
    ids.forEach((id, i) => {
      entries.set(id, {
        file_id: id,
        size,
        image_url: images[i]?.image_url ?? '',
      });
    });
    set({ thumbnailEntries: entries });
  } catch (e) {
    console.warn('Failed to load thumbnails:', e);
  }
},
```

- [ ] **Step 3: Verify TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add frontend/src/stores/useFilmstripStore.ts
git commit -m "fix(store): add URL.revokeObjectURL cleanup in loadThumbnails"
```

---

### Task 3: usePipelineStore — dirty 标记 + created_at + markClean

**Files:**
- Modify: `frontend/src/stores/usePipelineStore.ts`

**Covers spec items:** P2-3 (markDirty on V2 ops), P2-4 (preserve created_at), P2-13 (markClean after load/save)

- [ ] **Step 1: Add markDirty() calls to V2 operations**

Add `markDirty();` after the state update in each of these methods:
- `addOpNode` (approx line 210)
- `renameNodeV2` (approx line 215)
- `duplicateNode` (approx line 234)
- `toggleNode` (approx line 242)
- `connectNodes` (approx line 251)
- `disconnectNodes` (approx line 268)
- `setNodeParams` (approx line 273)

Pattern:
```typescript
addOpNode: async (opId, pos) => {
  const node = await pipelineApi.addNode(opId, pos);
  set((s) => { s.nodes.push(node); });
  markDirty();  // ← add after each V2 state mutation
},
```

- [ ] **Step 2: Fix saveGraph to preserve created_at**

Add a `pipelineCreatedAt` state field and update `saveGraph`:
```typescript
// In PipelineState interface:
pipelineCreatedAt?: number;

// saveGraph method:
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
  set({ pipelineCreatedAt: existingCreatedAt });
  markClean();
},
```

- [ ] **Step 3: Add markClean() after loadGraph and saveGraph**

```typescript
// loadGraph — after successful load:
    markClean();  // ← add after set()

// saveGraph — after successful save:
    markClean();  // already added in Step 2
```

- [ ] **Step 4: Verify TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/stores/usePipelineStore.ts
git commit -m "fix(store): add dirty marking to V2 ops, preserve created_at, markClean"
```

---

### Task 4: useBatchStore — 进度去重 + ID 冲突

**Files:**
- Modify: `frontend/src/stores/useBatchStore.ts`

**Covers spec items:** P2-5 (onBatchProgress dedup), P2-11 (createJob ID collision)

- [ ] **Step 1: Fix onBatchProgress dedup**

Replace the current queue-push logic:
```typescript
// Current:
if (payload.current_file) {
  const existing = s.queue.find((i) => i.file_name === payload.current_file);
  if (!existing) {
    s.queue.push({
      file_id: `batch_${Date.now()}_${s.queue.length}`,
      file_name: payload.current_file,
      status: 'processing',
      progress: 0,
    });
  }
}

// Fixed — use Set for dedup, use actual file name as file_id:
if (payload.current_file) {
  const seen = new Set(s.queue.map(i => i.file_name));
  if (!seen.has(payload.current_file)) {
    s.queue.push({
      file_id: payload.current_file,
      file_name: payload.current_file,
      status: 'processing' as const,
      progress: 0,
    });
  }
}
```

- [ ] **Step 2: Fix createJob ID collision**

```typescript
// Current:
const id = `batch_${Date.now()}`;

// Fixed — add random suffix:
const id = `batch_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
```

- [ ] **Step 3: Verify TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 4: Run existing tests**

```bash
cd frontend && npx vitest run 2>&1 | tail -10
```

Expected: All tests pass.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/stores/useBatchStore.ts
git commit -m "fix(store): dedup batch progress entries, fix job ID collision"
```

---

### Task 5: useAppStore — selectFile 反选 + loadFiles groups + addFiles 去重

**Files:**
- Modify: `frontend/src/stores/useAppStore.ts`

**Covers spec items:** P2-6 (selectFile deselect fix), P2-12 (loadFiles refreshes groups), P2-14 (addFiles dedup)

- [ ] **Step 1: Fix selectFile — clear selectedFileId on deselect**

```typescript
selectFile: (id, multi = false) => {
  set((s) => {
    if (multi) {
      const next = new Set(s.selectedFileIds);
      const wasPresent = next.has(id);
      if (wasPresent) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return {
        selectedFileIds: next,
        // On deselect: point to next selected file, or null if none
        selectedFileId: wasPresent
          ? (next.values().next().value ?? null)
          : id,
      };
    }
    // Single select
    return {
      selectedFileId: id,
      selectedFileIds: new Set([id]),
    };
  });
},
```

- [ ] **Step 2: Add groups refresh to loadFiles**

```typescript
loadFiles: async () => {
  try {
    const files = await filesApi.list();
    set({ files, library: files });
    // Also refresh groups
    try {
      const groups = await groupsApi.list();
      set({ groups });
    } catch {
      // groups non-critical, fail silently
    }
  } catch (e) {
    console.warn('Failed to load files:', e);
  }
},
```

Add `groupsApi` import at top:
```typescript
import { groupsApi } from '../api/groups';
```

- [ ] **Step 3: Fix addFiles dedup**

```typescript
// Find the addFiles method (V1 style) and addFilesById or similar
// Replace the simple concat with dedup logic:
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

- [ ] **Step 4: Verify TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/stores/useAppStore.ts
git commit -m "fix(store): selectFile deselect fix, loadFiles group refresh, addFiles dedup"
```

---

### Task 6: 小 Store 修复 — Plugin + Override + Toast

**Files:**
- Modify: `frontend/src/stores/usePluginStore.ts`
- Modify: `frontend/src/stores/useOverrideStore.ts`
- Modify: `frontend/src/stores/useToastStore.ts`

- [ ] **Step 1: Fix usePluginStore — add selectedCategory to filtering**

```typescript
// In usePluginStore.ts, find setSearch, loadPlugins, and setSelectedCategory
// Add an applyFilter function that accounts for both search and category:

function applyFilter(plugins: OperatorDescriptor[], query: string, category: string | null): OperatorDescriptor[] {
  let result = plugins;
  if (category) {
    result = result.filter(p => p.category === category);
  }
  if (query) {
    const q = query.toLowerCase();
    result = result.filter(
      p =>
        (p.display_name ?? p.name).toLowerCase().includes(q) ||
        p.id.toLowerCase().includes(q)
    );
  }
  return result;
}

// Update setSearch to also filter by category:
setSearch: (query) => {
  set((s) => ({
    searchQuery: query,
    filteredPlugins: applyFilter(s.plugins, query, s.selectedCategory),
  }));
},

// Add a setCategory action that filters:
setSelectedCategory: (id) => {
  set((s) => ({
    selectedCategory: id,
    filteredPlugins: applyFilter(s.plugins, s.searchQuery, id),
  }));
},

// Update loadPlugins to apply existing filter:
loadPlugins: async () => {
  try {
    const plugins = await operatorsApi.list();
    set((s) => ({
      plugins,
      filteredPlugins: applyFilter(plugins, s.searchQuery, s.selectedCategory),
    }));
  } catch (e) {
    console.warn('Failed to load plugins:', e);
  }
},

// Remove the old filteredOperators computed property if it exists
```

- [ ] **Step 2: Fix useOverrideStore — clearAllOverrides V2 + type cleanup**

```typescript
// Fix clearAllOverrides to also clear V2 state:
clearAllOverrides: () => set((s) => {
  s.images = {};           // V1
  s.overrides = {           // V2 — was missing
    all: {},
    template: {},
    group: {},
    image: {},
  };
}),

// Fix getOverrideStatus return type:
getOverrideStatus: (nodeId, key): 'inherited' | 'override' => {
  // Remove 'expression' from return type — it was never returned
  const state = get();
  for (const lvl of EMPTY_LEVELS) {
    if (state.overrides[lvl]?.[nodeId]?.[key] !== undefined) return 'override';
  }
  return 'inherited';
},
```

- [ ] **Step 3: Fix useToastStore — closure trap**

```typescript
// In useToastStore.ts, find the setTimeout in showToast:
// Current (closure captures stale s):
const timer = setTimeout(() => {
  set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
}, duration);

// Fixed (uses functional set, always gets latest state):
const timer = setTimeout(() => {
  set((state) => ({ toasts: state.toasts.filter(t => t.id !== id) }));
}, duration);
```

- [ ] **Step 4: Verify TypeScript**

```bash
cd frontend && npx tsc --noEmit 2>&1
```

Expected: 0 errors.

- [ ] **Step 5: Run tests**

```bash
cd frontend && npx vitest run 2>&1 | tail -10
```

Expected: All 43+ tests pass.

- [ ] **Step 6: Commit**

```bash
git add frontend/src/stores/usePluginStore.ts frontend/src/stores/useOverrideStore.ts frontend/src/stores/useToastStore.ts
git commit -m "fix(store): plugin category filter, override V2 clear, toast closure"
```
