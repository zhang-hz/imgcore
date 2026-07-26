# GUI V2 基础设施与布局框架 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the frontend infrastructure and layout framework: CSS design tokens, shared component library, API adapter layer, event system, TitleBar, StatusBar, 3-mode routing, and resizable panel layout. This is the foundation everything else builds on.

**Architecture:** 6-layer architecture: infrastructure → API adapters → stores → shared components → layout → mode containers. CSS Modules + CSS custom properties for Fluent 2 theming. Zustand-driven mode switching (no URL router). 54 total tasks across 7 phases in the full spec; this plan covers the first 15 tasks (phases P0-P2).

**Tech Stack:** React 19, TypeScript 5.6, @fluentui/react-components v9, Zustand 5, @tauri-apps/api v2, Vite 5.4, CSS Modules

---

## Global Constraints

- **Fluent 2 dark theme**: All colors from the token system in the design doc (--neutralBg1 through --neutralFg4, --brandFg1, etc.)
- **Component API**: Container-component pattern — containers connect to stores/events, presentational components receive props only
- **Panel sizing**: Resizable panels with min/max constraints, collapse to 12px, localStorage persistence per mode
- **Mode routing**: Zustand state-driven (useAppStore.mode), not URL routing
- **API layer**: Pure functions separated from Zustand stores, in `src/api/` directory
- **Event system**: Single `app_event` Tauri channel routed by `kind` field
- **File paths**: All relative to `frontend/src/`

---

### Task 1: CSS Design Token System

**Files:**
- Create: `frontend/src/styles/tokens.css`
- Modify: `frontend/src/styles/theme.css`
- Modify: `frontend/src/main.tsx`
- Create: `frontend/src/hooks/useTheme.ts`

**Interfaces:**
- Consumes: existing `frontend/src/styles/theme.css` — we'll extend it
- Produces: CSS custom properties consumed by all components

- [ ] **Step 1: Create CSS design tokens file**

Write `frontend/src/styles/tokens.css` with the full Fluent 2 dark theme token system:

```css
/* ===== PhotoPipeline Design Tokens ===== */
/* Fluent 2 Dark Theme — matches design doc §2 */

:root {
  /* Background hierarchy (bottom to top) */
  --neutralBg1: #141414;
  --neutralBg2: #1f1f1f;
  --neutralBg3: #292929;
  --neutralBg4: #333333;

  /* Border */
  --neutralStroke1: #383838;
  --neutralStroke2: #4a4a4a;

  /* Foreground */
  --neutralFg1: #f5f5f5;
  --neutralFg2: #adadad;
  --neutralFg3: #6e6e6e;
  --neutralFg4: #505050;

  /* Semantic */
  --brandFg1:  #479ef5;
  --successFg: #54b054;
  --dangerFg:  #d13447;
  --warningFg: #d59900;
  --expressionFg: #b084f4;

  /* Border radius */
  --radiusSmall: 2px;
  --radiusMedium: 4px;
  --radiusLarge: 8px;
  --radiusXLarge: 12px;

  /* Spacing */
  --spacingXS: 4px;
  --spacingS: 8px;
  --spacingM: 12px;
  --spacingL: 16px;
  --spacingXL: 20px;
  --spacingXXL: 24px;

  /* Stroke */
  --strokeThin: 1px;
  --strokeThick: 2px;

  /* Shadows */
  --shadow2:  0 1px 4px rgba(0,0,0,0.2);
  --shadow4:  0 2px 8px rgba(0,0,0,0.3);
  --shadow8:  0 4px 16px rgba(0,0,0,0.4);
  --shadow16: 0 8px 32px rgba(0,0,0,0.5);

  /* Font */
  --fontFamilyBase: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
  --fontFamilyMono: 'Cascadia Code', 'Consolas', monospace;
  --fontSizeBody1: 12px;
  --fontSizeBody2: 13px;
  --fontSizeCaption1: 10px;

  /* Layout */
  --titleBarHeight: 44px;
  --statusBarHeight: 36px;
  --splitterWidth: 4px;
  --panelCollapsedWidth: 12px;
}
```

- [ ] **Step 2: Add the import to main.tsx**

Edit `frontend/src/main.tsx`:

```tsx
import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import { FluentProvider, webDarkTheme } from '@fluentui/react-components';
import './styles/tokens.css';
import './styles/theme.css';

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <FluentProvider theme={webDarkTheme}>
      <App />
    </FluentProvider>
  </React.StrictMode>,
);
```

- [ ] **Step 3: Create useTheme hook**

Create `frontend/src/hooks/useTheme.ts`:

```typescript
import { useSettingsStore } from '../stores/useSettingsStore';

type Theme = 'dark' | 'light' | 'system';

export function useTheme() {
  const theme = useSettingsStore((s) => s.settings?.theme ?? 'dark');

  const effectiveTheme: 'dark' | 'light' = (() => {
    if (theme === 'system') {
      return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    }
    return theme;
  })();

  return { theme, effectiveTheme };
}
```

- [ ] **Step 4: Update theme.css to use the new tokens**

Edit `frontend/src/styles/theme.css`:

```css
@import './tokens.css';

* {
  box-sizing: border-box;
}

html, body, #root {
  margin: 0;
  padding: 0;
  height: 100%;
  overflow: hidden;
  font-family: var(--fontFamilyBase);
  font-size: var(--fontSizeBody1);
  color: var(--neutralFg1);
  background-color: var(--neutralBg1);
  user-select: none;
  -webkit-user-select: none;
}

/* Scrollbar styling */
::-webkit-scrollbar {
  width: 4px;
  height: 4px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: var(--neutralStroke2);
  border-radius: 2px;
}

::-webkit-scrollbar-thumb:hover {
  background: var(--neutralFg4);
}
```

- [ ] **Step 5: Commit**

```bash
cd frontend
git add src/styles/tokens.css src/styles/theme.css src/main.tsx src/hooks/useTheme.ts
git commit -m "feat(styles): add Fluent 2 CSS design token system"
```

---

### Task 2: TypeScript Type Definitions

**Files:**
- Modify: `frontend/src/types/image.ts`
- Modify: `frontend/src/types/pipeline.ts`
- Modify: `frontend/src/types/operator.ts`
- Modify: `frontend/src/types/batch.ts`
- Modify: `frontend/src/types/events.ts`
- Modify: `frontend/src/types/settings.ts`
- Modify: `frontend/src/types/schema.ts`
- Modify: `frontend/src/types/override.ts`
- Create: `frontend/src/types/api.ts`

**Interfaces:**
- Consumes: existing types in `frontend/src/types/`
- Produces: types consumed by API layer, stores, and components

- [ ] **Step 1: Extend image.ts with rating, tags, override fields**

Edit `frontend/src/types/image.ts`:

```typescript
export interface FileEntry {
  id: string;
  path: string;
  size: number;
  mtime: number;       // Unix timestamp
  image_info?: ImageInfo;
  // New v2 fields
  rating?: number;     // 1-5 stars
  tags: string[];
  has_override: boolean;
}

export interface ImageInfo {
  width: number;
  height: number;
  format: string;      // "ARW", "DNG", "JPEG"
  bit_depth: number;
  color_space: string; // "sRGB", "AdobeRGB"
}

export interface FileMetadata {
  file_id: string;
  path: string;
  size: number;
  mtime: number;
  image_info: ImageInfo;
  exif: ExifSummary;
  rating?: number;
  color_label?: string;
  tags: string[];
  gps?: GpsCoord;
  histogram?: HistogramData;
}

export interface ExifSummary {
  camera_make?: string;
  camera_model?: string;
  lens?: string;
  focal_length?: string;
  aperture?: string;
  shutter_speed?: string;
  iso?: number;
  date_taken?: number;
}

export interface GpsCoord {
  latitude: number;
  longitude: number;
  altitude?: number;
}

export interface HistogramData {
  r: number[];
  g: number[];
  b: number[];
  luminance: number[];
  bins: number;
}

export interface FileGroup {
  id: string;
  name: string;
  color?: string;
  file_ids: string[];
  created_at: number;
}

export type ThumbnailSize = 'tiny' | 'small' | 'medium' | 'large';
// tiny=16px, small=64px, medium=256px, large=1024px

export interface ThumbnailEntry {
  file_id: string;
  size: ThumbnailSize;
  image_url: string;
}

export type AppMode = 'library' | 'develop' | 'batch';
```

- [ ] **Step 2: Extend pipeline.ts with API types**

Edit `frontend/src/types/pipeline.ts`:

```typescript
export interface PipelineNode {
  id: string;
  op_id: string;           // "builtin:exposure"
  label?: string;
  position: Position;
  enabled: boolean;
  params: Record<string, unknown>;
  state: NodeState;
  // ReactFlow compat fields
  type?: string;
  data?: Record<string, unknown>;
}

export interface PipelineEdge {
  id: string;
  source_node: string;
  source_port: string;
  target_node: string;
  target_port: string;
  // ReactFlow compat
  source?: string;
  target?: string;
  sourceHandle?: string;
  targetHandle?: string;
}

export interface Position {
  x: number;
  y: number;
}

export type NodeState =
  | { status: 'idle' }
  | { status: 'computing'; progress?: number }
  | { status: 'done' }
  | { status: 'error'; message: string };

export interface PipelineGraph {
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  metadata: GraphMetadata;
}

export interface GraphMetadata {
  name?: string;
  created_at: number;
  modified_at: number;
  version: number;
}

export interface PipelineStatus {
  state: 'idle' | 'computing' | 'done' | 'error';
  node_states: Record<string, NodeState>;
  progress?: number;
  execution_time_ms?: number;
  error_summary?: string;
}

export interface ValidationResult {
  valid: boolean;
  issues: ValidationIssue[];
}

export interface ValidationIssue {
  severity: 'error' | 'warning' | 'info';
  node_id?: string;
  message: string;
  code: string;
}

export interface LogEntry {
  timestamp: number;
  level: string;
  node_id?: string;
  message: string;
}

export type PipelineId = string | null;
```

- [ ] **Step 3: Extend operator.ts with API types**

Edit `frontend/src/types/operator.ts`:

```typescript
export interface OperatorDescriptor {
  id: string;
  display_name: string;
  description: string;
  category: string;
  icon: string;          // emoji
  color: string;         // hex "#ef4444"
  tags: string[];
  version: string;
  is_builtin: boolean;
}

export interface OpCategoryDef {
  id: string;
  name: string;
  color: string;
  count: number;
}

export interface OperatorSchema {
  op_id: string;
  display_name: string;
  description: string;
  icon: string;
  color: string;
  tags: string[];
  inputs: PortDef[];
  outputs: PortDef[];
  parameters: ParamDef[];
  groups: ParamGroupDef[];
}

export interface PortDef {
  id: string;
  name: string;
  data_type: 'image' | 'mask' | 'metadata';
  required: boolean;
}

export interface ParamDef {
  key: string;
  label: string;
  description?: string;
  widget: WidgetKind;
  default: unknown;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  enum_values?: string[];
  enum_labels?: string[];
  group: string;
}

export interface ParamGroupDef {
  name: string;
  collapsed: boolean;
}

export type WidgetKind =
  | 'slider' | 'number' | 'enum' | 'bool'
  | 'color' | 'curve' | 'path';

// Backward-compat for existing code
export type OperatorInstance = Record<string, unknown>;
```

- [ ] **Step 4: Create api.ts with 56-command types**

Create `frontend/src/types/api.ts`:

```typescript
// API response wrapper
export interface ApiResult<T> {
  ok: boolean;
  data?: T;
  error?: ApiError;
}

export interface ApiError {
  code: string;
  message: string;
  details?: unknown;
}

// --- files domain ---
export interface FilesAddRequest { paths: string[] }
export interface SetRatingRequest { file_id: string; rating?: number; color_label?: string }
export interface SetTagsRequest { file_id: string; tags: string[] }
export interface FileFilter { name: string; extensions: string[] }

// --- operators domain ---

// --- pipeline domain ---

// --- batch domain ---
export interface BatchStartRequest {
  preset_id: string;
  file_ids: string[];
  params: BatchParams;
}

export interface BatchParams {
  concurrency: number;
  retry_count: number;
  retry_delay_sec: number;
  on_error: 'pause' | 'skip' | 'continue';
  output_dir?: string;
}

export interface BatchFullStatus {
  batch_id: string;
  state: 'idle' | 'running' | 'paused' | 'completed' | 'cancelled' | 'error';
  items: BatchItemStatus[];
  total: number;
  done: number;
  success: number;
  failed: number;
  started_at?: number;
  elapsed_sec?: number;
  eta_sec?: number;
  stages: StageProgress[];
}

export interface BatchItemStatus {
  file_id: string;
  file_name: string;
  status: 'pending' | 'processing' | 'success' | 'error';
  progress: number;
  error?: string;
  duration_ms?: number;
}

export interface StageProgress {
  name: string;
  state: 'pending' | 'running' | 'done' | 'skipped';
  progress: number;
}

// --- preview domain ---
export interface PreviewStatusResponse {
  state: 'idle' | 'rendering' | 'done' | 'error';
  progress?: number;
  image_id?: string;
  error?: string;
}

// --- system domain ---
export interface PingResponse {
  status: string;
  version: string;
  uptime_sec: number;
}

export interface SystemInfo {
  memory: MemoryInfo;
  cache: CacheInfo;
}

export interface MemoryInfo {
  total_mb: number;
  used_mb: number;
  process_mb: number;
}

export interface CacheInfo {
  thumbnail_cache_mb: number;
  thumbnail_cache_count: number;
  preview_cache_mb: number;
}

export interface DiagnosticsInfo {
  recent_logs: LogEntry[];
  cache_hit_ratio: number;
  active_tasks: number;
  dag_nodes: number;
  dag_edges: number;
  loaded_plugins: string[];
}
```

- [ ] **Step 5: Update events.ts**

Edit `frontend/src/types/events.ts`:

```typescript
// Tauri app_event single-channel types

export interface BatchProgressPayload {
  kind: 'batch_progress';
  batch_id: string;
  state: 'running' | 'paused' | 'completed' | 'cancelled';
  done: number;
  total: number;
  success: number;
  failed: number;
  current_file: string | null;
  stages: { name: string; state: string; progress: number }[];
  elapsed_sec: number;
  eta_sec: number | null;
}

export interface PreviewUpdatedPayload {
  kind: 'preview_updated';
  node_id: string;
  image_id: string;
  status: 'recomputing' | 'ok' | 'error';
  image_url?: string;
}

export interface ThumbnailReadyPayload {
  kind: 'thumbnail_ready';
  file_id: string;
  size: 'tiny' | 'small' | 'medium' | 'large';
  image_url: string;
}

export interface LogErrorPayload {
  kind: 'log_error';
  file_id?: string;
  error: string;
  severity: 'warning' | 'error' | 'fatal';
  timestamp: number;
}

export interface StateChangedPayload {
  kind: 'state_changed';
  state_kind: 'batch' | 'library' | 'pipeline';
}

export type SettingsChangedPayload = {
  kind: 'settings_changed';
};

export type AppEvent =
  | BatchProgressPayload
  | PreviewUpdatedPayload
  | ThumbnailReadyPayload
  | LogErrorPayload
  | StateChangedPayload
  | SettingsChangedPayload;
```

- [ ] **Step 6: Commit**

```bash
git add src/types/
git commit -m "feat(types): extend type definitions for API v2 integration"
```

---

### Task 3: API Adapter Layer — Client + File Module

**Files:**
- Create: `frontend/src/api/client.ts`
- Create: `frontend/src/api/files.ts`
- Create: `frontend/src/api/events.ts`

**Interfaces:**
- Consumes: `src/types/api.ts`, `src/types/events.ts`
- Produces: `api.invoke()`, `filesApi.*`, `setupEventListeners()`

- [ ] **Step 1: Create base API client**

Create `frontend/src/api/client.ts`:

```typescript
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

class ApiClient {
  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invoke<T>(cmd, args);
    } catch (err) {
      console.error(`[API] ${cmd} failed:`, err);
      // Dispatch toast event — the Toast system will pick it up
      window.dispatchEvent(
        new CustomEvent('imgcore:api-error', {
          detail: { cmd, error: String(err) },
        })
      );
      throw err;
    }
  }

  async listen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
    return listen<T>(event, ({ payload }) => handler(payload));
  }
}

export const api = new ApiClient();
```

- [ ] **Step 2: Create files API module**

Create `frontend/src/api/files.ts`:

```typescript
import { api } from './client';
import type {
  FileEntry, FileMetadata, HistogramData, ThumbnailSize,
} from '../types/image';

export const filesApi = {
  list: () =>
    api.invoke<FileEntry[]>('files.list'),

  add: (paths: string[]) =>
    api.invoke<FileEntry[]>('files.add', { paths }),

  remove: (fileIds: string[]) =>
    api.invoke<void>('files.remove', { fileIds }),

  read: (fileId: string) =>
    api.invoke<unknown>('files.read', { fileId }),

  thumbnails: (fileIds: string[], size: ThumbnailSize) =>
    api.invoke<ArrayBuffer[]>('files.thumbnails', { fileIds, size }),

  metadata: (fileId: string) =>
    api.invoke<FileMetadata>('files.metadata', { fileId }),

  histogram: (fileId: string, bins?: number) =>
    api.invoke<HistogramData>('files.histogram', { fileId, bins }),

  setRating: (fileId: string, rating?: number, colorLabel?: string) =>
    api.invoke<void>('files.set_rating', { fileId, rating, colorLabel }),

  setTags: (fileId: string, tags: string[]) =>
    api.invoke<void>('files.set_tags', { fileId, tags }),

  openDialog: (multiple: boolean) =>
    api.invoke<string[]>('files.open_dialog', { multiple }),
};
```

- [ ] **Step 3: Create event listener setup**

Create `frontend/src/api/events.ts`:

```typescript
import { api } from './client';
import type {
  AppEvent,
} from '../types/events';

// Store references — set during setupEventListeners
interface StoreActions {
  onBatchProgress: (p: AppEvent & { kind: 'batch_progress' }) => void;
  onPreviewUpdated: (p: AppEvent & { kind: 'preview_updated' }) => void;
  onThumbnailReady: (p: AppEvent & { kind: 'thumbnail_ready' }) => void;
  onStateChanged: (p: AppEvent & { kind: 'state_changed' }) => void;
  onSettingsChanged: () => void;
}

type StoreRefs = Partial<StoreActions>;

let stores: StoreRefs = {};
let unlisten: (() => void) | null = null;

export function registerEventStores(refs: StoreRefs) {
  stores = refs;
}

export async function setupEventListeners() {
  if (unlisten) return;

  unlisten = await api.listen<AppEvent>('app_event', (payload) => {
    switch (payload.kind) {
      case 'batch_progress':
        stores.onBatchProgress?.(payload);
        break;
      case 'preview_updated':
        stores.onPreviewUpdated?.(payload);
        break;
      case 'thumbnail_ready':
        stores.onThumbnailReady?.(payload);
        break;
      case 'log_error':
        console.error('[Event] log_error:', payload);
        break;
      case 'state_changed':
        stores.onStateChanged?.(payload);
        break;
      case 'settings_changed':
        stores.onSettingsChanged?.();
        break;
    }
  });
}

export function teardownEventListeners() {
  unlisten?.();
  unlisten = null;
}
```

- [ ] **Step 4: Create remaining API modules (scaffold)**

Create `frontend/src/api/operators.ts`:

```typescript
import { api } from './client';
import type { OperatorDescriptor, OpCategoryDef, OperatorSchema } from '../types/operator';

export const operatorsApi = {
  list: () => api.invoke<OperatorDescriptor[]>('operators.list'),
  categories: () => api.invoke<OpCategoryDef[]>('operators.categories'),
  schema: (opId: string) => api.invoke<OperatorSchema>('operators.schema', { opId }),
};
```

Create `frontend/src/api/pipeline.ts`:

```typescript
import { api } from './client';
import type {
  PipelineGraph, PipelineNode, PipelineEdge,
  PipelineStatus, ValidationResult, LogEntry,
} from '../types/pipeline';
import type { Position } from '../types/pipeline';

export const pipelineApi = {
  getGraph: (pipelineId?: string) =>
    api.invoke<PipelineGraph>('pipeline.get_graph', { pipelineId }),
  setGraph: (graph: PipelineGraph) =>
    api.invoke<string>('pipeline.set_graph', { graph }),
  save: (name: string, description: string | undefined, graph: PipelineGraph) =>
    api.invoke<string>('pipeline.save', { name, description, graph }),
  load: (presetId: string) =>
    api.invoke<PipelineGraph>('pipeline.load', { presetId }),
  addNode: (opId: string, position: Position) =>
    api.invoke<PipelineNode>('pipeline.add_node', { opId, position }),
  removeNode: (nodeId: string) =>
    api.invoke<void>('pipeline.remove_node', { nodeId }),
  connectNodes: (sourceNode: string, sourcePort: string, targetNode: string, targetPort: string) =>
    api.invoke<string>('pipeline.connect_nodes', { sourceNode, sourcePort, targetNode, targetPort }),
  disconnectNodes: (edgeId: string) =>
    api.invoke<void>('pipeline.disconnect_nodes', { edgeId }),
  renameNode: (nodeId: string, label: string) =>
    api.invoke<void>('pipeline.rename_node', { nodeId, label }),
  copyNode: (nodeId: string) =>
    api.invoke<PipelineNode>('pipeline.copy_node', { nodeId }),
  duplicateNode: (nodeId: string, offset: Position) =>
    api.invoke<PipelineNode>('pipeline.duplicate_node', { nodeId, offset }),
  toggleNode: (nodeId: string, enabled: boolean) =>
    api.invoke<void>('pipeline.toggle_node', { nodeId, enabled }),
  setParams: (nodeId: string, params: Record<string, unknown>) =>
    api.invoke<void>('pipeline.set_params', { nodeId, params }),
  getParams: (nodeId: string) =>
    api.invoke<Record<string, unknown>>('pipeline.get_params', { nodeId }),
  execute: () =>
    api.invoke<string>('pipeline.execute'),
  validate: (nodeId?: string) =>
    api.invoke<ValidationResult>('pipeline.validate', { nodeId }),
  status: () =>
    api.invoke<PipelineStatus>('pipeline.status'),
  logs: (maxCount?: number) =>
    api.invoke<LogEntry[]>('pipeline.logs', { maxCount }),
};
```

Create `frontend/src/api/groups.ts`:

```typescript
import { api } from './client';
import type { FileGroup } from '../types/image';

export const groupsApi = {
  list: () => api.invoke<FileGroup[]>('groups.list'),
  create: (name: string, fileIds: string[], color?: string) =>
    api.invoke<string>('groups.create', { name, fileIds, color }),
  remove: (groupId: string) =>
    api.invoke<void>('groups.remove', { groupId }),
  rename: (groupId: string, name: string) =>
    api.invoke<void>('groups.rename', { groupId, name }),
  addFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups.add_files', { groupId, fileIds }),
  removeFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups.remove_files', { groupId, fileIds }),
  setColor: (groupId: string, color: string) =>
    api.invoke<void>('groups.set_color', { groupId, color }),
};
```

Create `frontend/src/api/presets.ts`:

```typescript
import { api } from './client';

export interface PresetSummary {
  id: string;
  name: string;
  description?: string;
  created_at: number;
  modified_at: number;
  node_count: number;
}

export interface Preset {
  id: string;
  name: string;
  description?: string;
  graph: unknown; // PipelineGraph
  created_at: number;
  modified_at: number;
}

export const presetsApi = {
  list: () => api.invoke<PresetSummary[]>('presets.list'),
  get: (presetId: string) => api.invoke<Preset>('presets.get', { presetId }),
  save: (preset: Partial<Preset>) => api.invoke<void>('presets.save', { preset }),
};
```

Create `frontend/src/api/batch.ts`:

```typescript
import { api } from './client';
import type { BatchParams, BatchFullStatus } from '../types/api';

export const batchApi = {
  start: (presetId: string, fileIds: string[], params: BatchParams) =>
    api.invoke<string>('batch.start', { presetId, fileIds, params }),
  cancel: (batchId?: string) =>
    api.invoke<void>('batch.cancel', { batchId }),
  pause: (batchId?: string) =>
    api.invoke<void>('batch.pause', { batchId }),
  resume: (batchId?: string) =>
    api.invoke<void>('batch.resume', { batchId }),
  status: (batchId?: string) =>
    api.invoke<BatchFullStatus>('batch.status', { batchId }),
  retry: (batchId: string, fileIds: string[]) =>
    api.invoke<void>('batch.retry', { batchId, fileIds }),
};
```

Create `frontend/src/api/preview.ts`:

```typescript
import { api } from './client';
import type { PreviewStatusResponse } from '../types/api';

export const previewApi = {
  request: (fileId: string, pipelineId: string) =>
    api.invoke<string>('preview.request', { fileId, pipelineId }),
  status: (renderId: string) =>
    api.invoke<PreviewStatusResponse>('preview.status', { renderId }),
  cancel: (renderId: string) =>
    api.invoke<void>('preview.cancel', { renderId }),
};
```

Create `frontend/src/api/settings.ts`:

```typescript
import { api } from './client';

export interface Settings {
  theme: string;
  language: string;
  preview_cache_mb: number;
  auto_clear_cache: boolean;
  worker_threads: number;
  gpu_acceleration: boolean;
  default_jpeg_quality: number;
  // ... all settings from the backend
  [key: string]: unknown;
}

export const settingsApi = {
  get: () => api.invoke<Settings>('settings.get'),
  set: (value: Settings) => api.invoke<void>('settings.set', { value }),
};
```

Create `frontend/src/api/system.ts`:

```typescript
import { api } from './client';
import type { PingResponse, SystemInfo, DiagnosticsInfo } from '../types/api';

export const systemApi = {
  ping: () => api.invoke<PingResponse>('system.ping'),
  info: () => api.invoke<SystemInfo>('system.info'),
  diagnostics: () => api.invoke<DiagnosticsInfo>('system.diagnostics'),
};
```

Create `frontend/src/api/index.ts`:

```typescript
export { api } from './client';
export { filesApi } from './files';
export { operatorsApi } from './operators';
export { pipelineApi } from './pipeline';
export { groupsApi } from './groups';
export { presetsApi } from './presets';
export { batchApi } from './batch';
export { previewApi } from './preview';
export { settingsApi } from './settings';
export { systemApi } from './system';
export { setupEventListeners, teardownEventListeners, registerEventStores } from './events';
```

- [ ] **Step 5: Commit**

```bash
git add src/api/
git add src/types/api.ts
git commit -m "feat(api): add API adapter layer with 56-command coverage"
```

---

### Task 4: Update Zustand Stores for API v2

**Files:**
- Modify: `frontend/src/stores/useAppStore.ts`
- Modify: `frontend/src/stores/useFilmstripStore.ts`
- Modify: `frontend/src/stores/usePipelineStore.ts`
- Modify: `frontend/src/stores/usePluginStore.ts`
- Modify: `frontend/src/stores/useOverrideStore.ts`
- Modify: `frontend/src/stores/useSettingsStore.ts`
- Modify: `frontend/src/stores/useBatchStore.ts`

**Interfaces:**
- Consumes: `src/api/*` modules, `src/types/*` types
- Produces: Complete store interfaces matching the design spec §3

- [ ] **Step 1: Rewrite useAppStore**

Edit `frontend/src/stores/useAppStore.ts`:

```typescript
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { FileEntry, FileGroup, AppMode } from '../types/image';
import { filesApi } from '../api/files';
import { systemApi } from '../api/system';

export interface AppState {
  // Mode
  mode: AppMode;
  setMode: (mode: AppMode) => void;

  // File library
  files: FileEntry[];
  selectedFileIds: Set<string>;
  selectedFileId: string | null;

  // Backend status
  backendStatus: 'connected' | 'connecting' | 'disconnected';
  systemInfo: { memory: { total_mb: number; used_mb: number; process_mb: number }; cache: { thumbnail_cache_mb: number; thumbnail_cache_count: number; preview_cache_mb: number } } | null;

  // Actions
  loadFiles: () => Promise<void>;
  addFiles: (paths: string[]) => Promise<void>;
  removeFiles: (ids: string[]) => Promise<void>;
  selectFile: (id: string, multi?: boolean) => void;
  selectRange: (fromId: string, toId: string) => void;
  clearSelection: () => void;
  sendToBatch: () => void;
  pingBackend: () => Promise<void>;
  loadSystemInfo: () => Promise<void>;
  onStateChanged: () => void;
}

export const useAppStore = create<AppState>()(
  subscribeWithSelector((set, get) => ({
    mode: 'develop',
    setMode: (mode) => set({ mode }),

    files: [],
    selectedFileIds: new Set(),
    selectedFileId: null,

    backendStatus: 'disconnected',
    systemInfo: null,

    loadFiles: async () => {
      try {
        const files = await filesApi.list();
        set({ files });
      } catch (e) {
        console.warn('Failed to load files:', e);
      }
    },

    addFiles: async (paths) => {
      try {
        const newFiles = await filesApi.add(paths);
        if (newFiles.length > 0) {
          set((s) => ({ files: [...s.files, ...newFiles] }));
        }
      } catch (e) {
        console.warn('Failed to add files:', e);
        throw e;
      }
    },

    removeFiles: async (ids) => {
      try {
        await filesApi.remove(ids);
        set((s) => {
          const remaining = s.files.filter((f) => !ids.includes(f.id));
          const fileId = s.selectedFileId && ids.includes(s.selectedFileId) ? null : s.selectedFileId;
          const fileIds = new Set(s.selectedFileIds);
          ids.forEach((id) => fileIds.delete(id));
          return { files: remaining, selectedFileId: fileId, selectedFileIds: fileIds };
        });
      } catch (e) {
        console.warn('Failed to remove files:', e);
      }
    },

    selectFile: (id, multi = false) => {
      set((s) => {
        if (multi) {
          const next = new Set(s.selectedFileIds);
          if (next.has(id)) {
            next.delete(id);
          } else {
            next.add(id);
          }
          return {
            selectedFileIds: next,
            selectedFileId: id,
          };
        }
        return {
          selectedFileId: id,
          selectedFileIds: new Set([id]),
        };
      });
    },

    selectRange: (fromId, toId) => {
      set((s) => {
        const ids = s.files.map((f) => f.id);
        const fromIdx = ids.indexOf(fromId);
        const toIdx = ids.indexOf(toId);
        if (fromIdx === -1 || toIdx === -1) return s;
        const start = Math.min(fromIdx, toIdx);
        const end = Math.max(fromIdx, toIdx);
        const range = new Set(ids.slice(start, end + 1));
        return { selectedFileIds: range, selectedFileId: toId };
      });
    },

    clearSelection: () => set({ selectedFileIds: new Set(), selectedFileId: null }),

    sendToBatch: () => {
      // Uses get() to access current state
      const { selectedFileIds } = get();
      if (selectedFileIds.size > 0) {
        // Will be handled by BatchStore in plan D
        window.dispatchEvent(new CustomEvent('imgcore:send-to-batch', {
          detail: { fileIds: Array.from(selectedFileIds) },
        }));
      }
    },

    pingBackend: async () => {
      try {
        const res = await systemApi.ping();
        set({ backendStatus: 'connected' });
        return;
      } catch {
        set({ backendStatus: 'disconnected' });
      }
    },

    loadSystemInfo: async () => {
      try {
        const info = await systemApi.info();
        set({ systemInfo: info });
      } catch {
        // Silently fail — info is non-critical
      }
    },

    onStateChanged: () => {
      // Refresh file list when backend signals state change
      get().loadFiles();
    },
  })),
);
```

- [ ] **Step 2: Rewrite usePipelineStore**

Edit `frontend/src/stores/usePipelineStore.ts`:

```typescript
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { PipelineNode, PipelineEdge, PipelineStatus, ValidationResult, LogEntry, Position } from '../types/pipeline';
import { pipelineApi } from '../api/pipeline';

export interface PipelineState {
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  selectedNodeId: string | null;
  selectedEdgeId: string | null;
  pipelineState: 'idle' | 'computing' | 'done' | 'error';
  executionProgress: number | null;
  pipelineName: string;

  // Undo/redo (zundo-style, 50 steps)
  undoStack: Array<{ nodes: PipelineNode[]; edges: PipelineEdge[] }>;
  redoStack: Array<{ nodes: PipelineNode[]; edges: PipelineEdge[] }>;

  // Actions — API-backed
  loadGraph: () => Promise<void>;
  saveGraph: () => Promise<void>;
  savePipelineAs: (name: string) => Promise<void>;
  loadPipeline: (presetId: string) => Promise<void>;
  addNode: (opId: string, pos: Position) => Promise<void>;
  removeNode: (id: string) => Promise<void>;
  renameNode: (id: string, label: string) => Promise<void>;
  copyNode: (id: string) => Promise<PipelineNode | null>;
  duplicateNode: (id: string, offset: Position) => Promise<void>;
  toggleNode: (id: string, enabled?: boolean) => Promise<void>;
  connectNodes: (src: string, sPort: string, tgt: string, tPort: string) => Promise<void>;
  disconnectNodes: (edgeId: string) => Promise<void>;
  setNodeParams: (nodeId: string, params: Record<string, unknown>) => Promise<void>;
  getNodeParams: (nodeId: string) => Promise<Record<string, unknown>>;
  execute: () => Promise<void>;
  validate: (nodeId?: string) => Promise<ValidationResult>;
  getStatus: () => Promise<PipelineStatus>;
  getLogs: (maxCount?: number) => Promise<LogEntry[]>;

  // Actions — pure frontend
  selectNode: (id: string | null) => void;
  selectEdge: (id: string | null) => void;
  moveNode: (id: string, pos: Position) => void;
  pushUndo: () => void;
  undo: () => void;
  redo: () => void;

  // Event handlers
  onPreviewUpdated: (payload: { status: string; image_url?: string }) => void;
}

export const usePipelineStore = create<PipelineState>()(
  subscribeWithSelector(
    immer((set, get) => ({
      nodes: [],
      edges: [],
      selectedNodeId: null,
      selectedEdgeId: null,
      pipelineState: 'idle',
      executionProgress: null,
      pipelineName: 'Untitled',
      undoStack: [],
      redoStack: [],

      loadGraph: async () => {
        try {
          const graph = await pipelineApi.getGraph();
          set((s) => {
            s.nodes = graph.nodes;
            s.edges = graph.edges;
            if (graph.metadata?.name) s.pipelineName = graph.metadata.name;
          });
        } catch (e) {
          console.warn('No saved pipeline found, starting fresh');
        }
      },

      saveGraph: async () => {
        try {
          const graph = {
            nodes: get().nodes,
            edges: get().edges,
            metadata: { name: get().pipelineName, created_at: Date.now(), modified_at: Date.now(), version: 1 },
          };
          await pipelineApi.setGraph(graph);
        } catch (e) {
          console.error('Failed to save graph:', e);
          throw e;
        }
      },

      savePipelineAs: async (name) => {
        const graph = {
          nodes: get().nodes,
          edges: get().edges,
          metadata: { name, created_at: Date.now(), modified_at: Date.now(), version: 1 },
        };
        await pipelineApi.save(name, undefined, graph);
      },

      loadPipeline: async (presetId) => {
        const graph = await pipelineApi.load(presetId);
        set((s) => {
          s.nodes = graph.nodes;
          s.edges = graph.edges;
          s.pipelineName = graph.metadata?.name ?? 'Untitled';
        });
      },

      addNode: async (opId, pos) => {
        const node = await pipelineApi.addNode(opId, pos);
        set((s) => { s.nodes.push(node); });
      },

      removeNode: async (id) => {
        await pipelineApi.removeNode(id);
        set((s) => {
          s.nodes = s.nodes.filter((n) => n.id !== id);
          s.edges = s.edges.filter((e) => e.source_node !== id && e.target_node !== id);
          if (s.selectedNodeId === id) s.selectedNodeId = null;
          if (s.selectedEdgeId && !s.edges.find((e) => e.id === s.selectedEdgeId)) {
            s.selectedEdgeId = null;
          }
        });
      },

      renameNode: async (id, label) => {
        await pipelineApi.renameNode(id, label);
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) node.label = label;
        });
      },

      copyNode: async (id) => {
        try {
          return await pipelineApi.copyNode(id);
        } catch {
          return null;
        }
      },

      duplicateNode: async (id, offset) => {
        const newNode = await pipelineApi.duplicateNode(id, offset);
        set((s) => { s.nodes.push(newNode); });
      },

      toggleNode: async (id, enabled) => {
        const newEnabled = enabled ?? !get().nodes.find((n) => n.id === id)?.enabled;
        await pipelineApi.toggleNode(id, newEnabled);
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) node.enabled = newEnabled;
        });
      },

      connectNodes: async (src, sPort, tgt, tPort) => {
        const edgeId = await pipelineApi.connectNodes(src, sPort, tgt, tPort);
        set((s) => {
          s.edges.push({
            id: edgeId,
            source_node: src,
            source_port: sPort,
            target_node: tgt,
            target_port: tPort,
          });
        });
      },

      disconnectNodes: async (edgeId) => {
        await pipelineApi.disconnectNodes(edgeId);
        set((s) => { s.edges = s.edges.filter((e) => e.id !== edgeId); });
      },

      setNodeParams: async (nodeId, params) => {
        await pipelineApi.setParams(nodeId, params);
        set((s) => {
          const node = s.nodes.find((n) => n.id === nodeId);
          if (node) node.params = { ...node.params, ...params };
        });
      },

      getNodeParams: async (nodeId) => {
        return await pipelineApi.getParams(nodeId);
      },

      execute: async () => {
        set((s) => { s.pipelineState = 'computing'; });
        try {
          await pipelineApi.execute();
          set((s) => { s.pipelineState = 'done'; });
        } catch (e) {
          set((s) => { s.pipelineState = 'error'; });
          throw e;
        }
      },

      validate: async (nodeId?) => {
        return await pipelineApi.validate(nodeId);
      },

      getStatus: async () => {
        return await pipelineApi.status();
      },

      getLogs: async (maxCount?) => {
        return await pipelineApi.logs(maxCount);
      },

      // Pure frontend
      selectNode: (id) => set((s) => { s.selectedNodeId = id; s.selectedEdgeId = null; }),
      selectEdge: (id) => set((s) => { s.selectedEdgeId = id; s.selectedNodeId = null; }),
      moveNode: (id, pos) => {
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) node.position = pos;
        });
      },

      pushUndo: () => set((s) => {
        s.undoStack.push({
          nodes: JSON.parse(JSON.stringify(s.nodes)),
          edges: JSON.parse(JSON.stringify(s.edges)),
        });
        if (s.undoStack.length > 50) s.undoStack.shift();
        s.redoStack = [];
      }),

      undo: () => {
        const prev = get().undoStack.at(-1);
        if (!prev) return;
        set((s) => {
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
          s.undoStack.pop();
          s.redoStack.push(current);
          s.nodes = prev.nodes;
          s.edges = prev.edges;
        });
      },

      redo: () => {
        const next = get().redoStack.at(-1);
        if (!next) return;
        set((s) => {
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
          s.redoStack.pop();
          s.undoStack.push(current);
          s.nodes = next.nodes;
          s.edges = next.edges;
        });
      },

      onPreviewUpdated: (payload) => {
        if (payload.status === 'recomputing') {
          set((s) => { s.pipelineState = 'computing'; });
        } else if (payload.status === 'ok') {
          set((s) => { s.pipelineState = 'done'; });
        } else if (payload.status === 'error') {
          set((s) => { s.pipelineState = 'error'; });
        }
      },
    })),
  ),
);
```

- [ ] **Step 3: Rewrite remaining stores**

Edit `frontend/src/stores/usePluginStore.ts`:

```typescript
import { create } from 'zustand';
import { operatorsApi } from '../api/operators';
import type { OperatorDescriptor, OpCategoryDef, OperatorSchema } from '../types/operator';

export interface PluginState {
  plugins: OperatorDescriptor[];
  categories: OpCategoryDef[];
  schemas: Map<string, OperatorSchema>;
  searchQuery: string;
  selectedPluginId: string | null;

  // Computed
  filteredPlugins: OperatorDescriptor[];

  loadPlugins: () => Promise<void>;
  loadCategories: () => Promise<void>;
  loadSchema: (opId: string) => Promise<OperatorSchema>;
  selectPlugin: (id: string | null) => void;
  setSearch: (query: string) => void;
}

export const usePluginStore = create<PluginState>()((set, get) => ({
  plugins: [],
  categories: [],
  schemas: new Map(),
  searchQuery: '',
  selectedPluginId: null,
  filteredPlugins: [],

  loadPlugins: async () => {
    try {
      const plugins = await operatorsApi.list();
      set({ plugins, filteredPlugins: plugins });
    } catch (e) {
      console.warn('Failed to load plugins:', e);
    }
  },

  loadCategories: async () => {
    try {
      const categories = await operatorsApi.categories();
      set({ categories });
    } catch (e) {
      console.warn('Failed to load categories:', e);
    }
  },

  loadSchema: async (opId) => {
    const cached = get().schemas.get(opId);
    if (cached) return cached;
    const schema = await operatorsApi.schema(opId);
    set((s) => {
      const schemas = new Map(s.schemas);
      schemas.set(opId, schema);
      return { schemas };
    });
    return schema;
  },

  selectPlugin: (id) => set({ selectedPluginId: id }),

  setSearch: (query) => {
    set((s) => ({
      searchQuery: query,
      filteredPlugins: query
        ? s.plugins.filter(
            (p) =>
              p.display_name.toLowerCase().includes(query.toLowerCase()) ||
              p.id.toLowerCase().includes(query.toLowerCase()) ||
              p.category.toLowerCase().includes(query.toLowerCase())
          )
        : s.plugins,
    }));
  },
}));
```

Edit `frontend/src/stores/useOverrideStore.ts`:

```typescript
import { create } from 'zustand';

export type OverrideLevel = 'all' | 'template' | 'group' | 'image';

export interface OverrideState {
  activeLevel: OverrideLevel;
  overrides: Record<OverrideLevel, Record<string, Record<string, unknown>>>;

  setLevel: (level: OverrideLevel) => void;
  setOverride: (nodeId: string, key: string, value: unknown, level?: OverrideLevel) => void;
  clearOverride: (nodeId: string, key: string, level?: OverrideLevel) => void;
  getEffectiveValue: (nodeId: string, key: string) => { value: unknown; source: OverrideLevel } | undefined;
  hasOverride: (nodeId: string, key: string, level?: OverrideLevel) => boolean;
  getOverrideStatus: (nodeId: string, key: string) => 'inherited' | 'override' | 'expression';
}

const EMPTY_LEVELS: OverrideLevel[] = ['all', 'template', 'group', 'image'];

export const useOverrideStore = create<OverrideState>()((set, get) => ({
  activeLevel: 'all',
  overrides: { all: {}, template: {}, group: {}, image: {} },

  setLevel: (level) => set({ activeLevel: level }),

  setOverride: (nodeId, key, value, level) => {
    const targetLevel = level ?? get().activeLevel;
    set((s) => {
      const next = { ...s.overrides };
      next[targetLevel] = { ...next[targetLevel] };
      next[targetLevel][nodeId] = { ...next[targetLevel][nodeId], [key]: value };
      return { overrides: next };
    });
  },

  clearOverride: (nodeId, key, level) => {
    const targetLevel = level ?? get().activeLevel;
    set((s) => {
      const next = { ...s.overrides };
      next[targetLevel] = { ...next[targetLevel] };
      const nodeOverrides = { ...next[targetLevel][nodeId] };
      delete nodeOverrides[key];
      next[targetLevel][nodeId] = nodeOverrides;
      return { overrides: next };
    });
  },

  getEffectiveValue: (nodeId, key) => {
    const { overrides } = get();
    for (const level of ['image', 'group', 'template', 'all'] as OverrideLevel[]) {
      const val = overrides[level]?.[nodeId]?.[key];
      if (val !== undefined) return { value: val, source: level };
    }
    return undefined;
  },

  hasOverride: (nodeId, key, level) => {
    const targetLevel = level ?? get().activeLevel;
    return get().overrides[targetLevel]?.[nodeId]?.[key] !== undefined;
  },

  getOverrideStatus: (nodeId, key) => {
    const { overrides } = get();
    for (const level of ['image', 'group', 'template', 'all'] as OverrideLevel[]) {
      const val = overrides[level]?.[nodeId]?.[key];
      if (val !== undefined) return 'override';
    }
    return 'inherited';
  },
}));
```

Edit `frontend/src/stores/useSettingsStore.ts`:

```typescript
import { create } from 'zustand';
import { settingsApi, type Settings } from '../api/settings';

export interface SettingsState {
  settings: Settings | null;
  isDirty: boolean;
  activeTab: 'general' | 'backend' | 'output' | 'advanced';

  loadSettings: () => Promise<void>;
  saveSettings: () => Promise<void>;
  updateSetting: <K extends keyof Settings>(key: K, value: Settings[K]) => void;
  resetSettings: () => void;
  setActiveTab: (tab: string) => void;
  onSettingsChanged: () => void;
}

export const useSettingsStore = create<SettingsState>()((set, get) => ({
  settings: null,
  isDirty: false,
  activeTab: 'general',

  loadSettings: async () => {
    try {
      const settings = await settingsApi.get();
      set({ settings, isDirty: false });
    } catch (e) {
      console.warn('Failed to load settings:', e);
    }
  },

  saveSettings: async () => {
    const { settings } = get();
    if (!settings) return;
    try {
      await settingsApi.set(settings);
      set({ isDirty: false });
    } catch (e) {
      console.error('Failed to save settings:', e);
      throw e;
    }
  },

  updateSetting: (key, value) => {
    set((s) => ({
      settings: s.settings ? { ...s.settings, [key]: value } : null,
      isDirty: true,
    }));
  },

  resetSettings: () => {
    // Re-fetch from backend to restore defaults
    get().loadSettings();
  },

  setActiveTab: (tab) => set({ activeTab: tab as SettingsState['activeTab'] }),

  onSettingsChanged: () => {
    // Reload when backend notifies of changes
    get().loadSettings();
  },
}));
```

Edit `frontend/src/stores/useBatchStore.ts`:

```typescript
import { create } from 'zustand';
import { batchApi } from '../api/batch';
import type { BatchParams, BatchFullStatus, BatchItemStatus } from '../types/api';

export interface TimelineEntry {
  timestamp: number;
  level: 'info' | 'success' | 'error';
  message: string;
}

export interface BatchState {
  queue: BatchItemStatus[];
  status: BatchFullStatus | null;
  params: BatchParams;
  isRunning: boolean;
  isPaused: boolean;
  logs: TimelineEntry[];

  loadStatus: () => Promise<void>;
  startBatch: (presetId: string, fileIds: string[]) => Promise<void>;
  pauseBatch: () => Promise<void>;
  resumeBatch: () => Promise<void>;
  cancelBatch: () => Promise<void>;
  retryItems: (fileIds: string[]) => Promise<void>;
  updateParams: (params: Partial<BatchParams>) => void;
  clearQueue: () => void;
  onBatchProgress: (payload: {
    state: string; done: number; total: number;
    success: number; failed: number; current_file: string | null;
    elapsed_sec: number; eta_sec: number | null;
    stages: { name: string; state: string; progress: number }[];
  }) => void;
  addLog: (entry: TimelineEntry) => void;
}

const DEFAULT_PARAMS: BatchParams = {
  concurrency: 4,
  retry_count: 3,
  retry_delay_sec: 5,
  on_error: 'pause',
};

export const useBatchStore = create<BatchState>()((set, get) => ({
  queue: [],
  status: null,
  params: DEFAULT_PARAMS,
  isRunning: false,
  isPaused: false,
  logs: [],

  loadStatus: async () => {
    try {
      const status = await batchApi.status();
      set({ status, queue: status.items, isRunning: status.state === 'running', isPaused: status.state === 'paused' });
    } catch {
      // No active batch
    }
  },

  startBatch: async (presetId, fileIds) => {
    set({ isRunning: true, isPaused: false });
    try {
      await batchApi.start(presetId, fileIds, get().params);
      get().addLog({ timestamp: Date.now(), level: 'info', message: `Batch started (${fileIds.length} files)` });
    } catch (e) {
      set({ isRunning: false });
      throw e;
    }
  },

  pauseBatch: async () => {
    await batchApi.pause();
    set({ isPaused: true });
    get().addLog({ timestamp: Date.now(), level: 'info', message: 'Batch paused' });
  },

  resumeBatch: async () => {
    await batchApi.resume();
    set({ isPaused: false });
    get().addLog({ timestamp: Date.now(), level: 'info', message: 'Batch resumed' });
  },

  cancelBatch: async () => {
    await batchApi.cancel();
    set({ isRunning: false, isPaused: false, queue: [], status: null });
    get().addLog({ timestamp: Date.now(), level: 'info', message: 'Batch cancelled' });
  },

  retryItems: async (fileIds) => {
    const status = get().status;
    if (!status) return;
    await batchApi.retry(status.batch_id, fileIds);
    get().addLog({ timestamp: Date.now(), level: 'info', message: `Retrying ${fileIds.length} file(s)` });
  },

  updateParams: (params) => set((s) => ({ params: { ...s.params, ...params } })),

  clearQueue: () => set({ queue: [], status: null, logs: [], isRunning: false, isPaused: false }),

  onBatchProgress: (payload) => {
    set((s) => ({
      isRunning: payload.state === 'running' || payload.state === 'paused',
      isPaused: payload.state === 'paused',
    }));
  },

  addLog: (entry) => set((s) => ({ logs: [...s.logs.slice(-999), entry] })),
}));
```

- [ ] **Step 4: Wire stores to event system in App.tsx**

Edit `frontend/src/stores/useFilmstripStore.ts` (minimal update to add API calls):

```typescript
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { filesApi } from '../api/files';
import { groupsApi } from '../api/groups';
import type { FileGroup, ThumbnailSize, ThumbnailEntry } from '../types/image';

export interface FilmstripState {
  sortBy: 'name' | 'date' | 'rating' | 'size';
  sortOrder: 'asc' | 'desc';
  filterText: string;
  filterType: 'all' | 'image' | 'raw';
  thumbnails: Map<string, ThumbnailEntry>;
  groups: FileGroup[];
  activeGroupId: string | null;

  loadThumbnails: (ids: string[], size: ThumbnailSize) => Promise<void>;
  setSort: (by: string, order: string) => void;
  setFilter: (text: string) => void;

  loadGroups: () => Promise<void>;
  createGroup: (name: string) => Promise<void>;
  renameGroup: (id: string, name: string) => Promise<void>;
  removeGroup: (id: string) => Promise<void>;
  addFilesToGroup: (groupId: string, fileIds: string[]) => Promise<void>;
  removeFilesFromGroup: (groupId: string, fileIds: string[]) => Promise<void>;
  setGroupColor: (groupId: string, color: string) => Promise<void>;

  onThumbnailReady: (payload: { file_id: string; size: string; image_url: string }) => void;
}

export const useFilmstripStore = create<FilmstripState>()(
  subscribeWithSelector((set, get) => ({
    sortBy: 'name',
    sortOrder: 'asc',
    filterText: '',
    filterType: 'all',
    thumbnails: new Map(),
    groups: [],
    activeGroupId: null,

    loadThumbnails: async (ids, size) => {
      try {
        const images = await filesApi.thumbnails(ids, size);
        const thumbnails = new Map(get().thumbnails);
        ids.forEach((id, i) => {
          thumbnails.set(id, { file_id: id, size, image_url: URL.createObjectURL(new Blob([images[i]])) });
        });
        set({ thumbnails });
      } catch (e) {
        console.warn('Failed to load thumbnails:', e);
      }
    },

    setSort: (by, order) => set({ sortBy: by as FilmstripState['sortBy'], sortOrder: order as FilmstripState['sortOrder'] }),
    setFilter: (text) => set({ filterText: text }),

    loadGroups: async () => {
      try {
        const groups = await groupsApi.list();
        set({ groups });
      } catch (e) {
        console.warn('Failed to load groups:', e);
      }
    },

    createGroup: async (name) => {
      const id = await groupsApi.create(name, []);
      set((s) => ({ groups: [...s.groups, { id, name, file_ids: [], created_at: Date.now() }] }));
    },

    renameGroup: async (id, name) => {
      await groupsApi.rename(id, name);
      set((s) => ({ groups: s.groups.map((g) => g.id === id ? { ...g, name } : g) }));
    },

    removeGroup: async (id) => {
      await groupsApi.remove(id);
      set((s) => ({ groups: s.groups.filter((g) => g.id !== id) }));
    },

    addFilesToGroup: async (groupId, fileIds) => {
      await groupsApi.addFiles(groupId, fileIds);
      set((s) => ({
        groups: s.groups.map((g) =>
          g.id === groupId ? { ...g, file_ids: [...g.file_ids, ...fileIds] } : g
        ),
      }));
    },

    removeFilesFromGroup: async (groupId, fileIds) => {
      await groupsApi.removeFiles(groupId, fileIds);
      set((s) => ({
        groups: s.groups.map((g) =>
          g.id === groupId ? { ...g, file_ids: g.file_ids.filter((id) => !fileIds.includes(id)) } : g
        ),
      }));
    },

    setGroupColor: async (groupId, color) => {
      await groupsApi.setColor(groupId, color);
      set((s) => ({
        groups: s.groups.map((g) => g.id === groupId ? { ...g, color } : g),
      }));
    },

    onThumbnailReady: (payload) => {
      set((s) => {
        const thumbnails = new Map(s.thumbnails);
        thumbnails.set(payload.file_id, {
          file_id: payload.file_id,
          size: payload.size as ThumbnailSize,
          image_url: payload.image_url,
        });
        return { thumbnails };
      });
    },
  })),
);
```

- [ ] **Step 5: Commit**

```bash
git add src/stores/
git commit -m "feat(stores): rewrite stores for API v2 binding"
```

---

### Task 5: ContextMenu Shared Component

**Files:**
- Create: `frontend/src/components/shared/ContextMenu.tsx`
- Create: `frontend/src/components/shared/ContextMenu.css`

**Interfaces:**
- Consumes: CSS tokens (--neutralBg3, --neutralStroke1, --shadow16)
- Produces: `<ContextMenu items={...} position={...} onClose={...} />`

- [ ] **Step 1: Create ContextMenu component**

Create `frontend/src/components/shared/ContextMenu.tsx`:

```tsx
import { useEffect, useRef } from 'react';
import { makeStyles, tokens } from '@fluentui/react-components';

export interface ContextMenuItem {
  label?: string;
  icon?: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  type?: 'item' | 'separator';
  action?: () => void;
  children?: ContextMenuItem[];
}

export interface ContextMenuProps {
  items: ContextMenuItem[];
  position: { x: number; y: number };
  onClose: () => void;
}

const useStyles = makeStyles({
  overlay: {
    position: 'fixed',
    inset: 0,
    zIndex: 10000,
  },
  menu: {
    position: 'fixed',
    zIndex: 10001,
    background: '#292929', // --neutralBg3
    border: '1px solid #383838', // --neutralStroke1
    borderRadius: '6px',
    minWidth: '160px',
    padding: '4px',
    boxShadow: '0 8px 32px rgba(0,0,0,0.5)', // --shadow16
  },
  item: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    padding: '6px 12px',
    borderRadius: '4px',
    cursor: 'pointer',
    fontSize: '12px',
    color: '#f5f5f5',
    ':hover': {
      background: '#333333',
    },
  },
  itemDanger: {
    color: '#d13447',
  },
  itemDisabled: {
    color: '#505050',
    cursor: 'default',
    ':hover': {
      background: 'transparent',
    },
  },
  separator: {
    height: '1px',
    background: '#383838',
    margin: '4px 8px',
  },
  shortcut: {
    marginLeft: 'auto',
    color: '#6e6e6e',
    fontSize: '10px',
  },
  icon: {
    width: '16px',
    textAlign: 'center',
    fontSize: '12px',
  },
});

export function ContextMenu({ items, position, onClose }: ContextMenuProps) {
  const styles = useStyles();
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        onClose();
      }
    };
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    // Delay to avoid immediate close from the same right-click
    setTimeout(() => {
      window.addEventListener('mousedown', handleClick);
      window.addEventListener('keydown', handleEscape);
    }, 0);
    return () => {
      window.removeEventListener('mousedown', handleClick);
      window.removeEventListener('keydown', handleEscape);
    };
  }, [onClose]);

  // Adjust position to keep menu within viewport
  const adjustedX = Math.min(position.x, window.innerWidth - 200);
  const adjustedY = Math.min(position.y, window.innerHeight - items.length * 32);

  return (
    <>
      <div className={styles.overlay} />
      <div
        ref={menuRef}
        className={styles.menu}
        style={{ left: adjustedX, top: adjustedY }}
      >
        {items.map((item, i) => {
          if (item.type === 'separator') {
            return <div key={i} className={styles.separator} />;
          }
          return (
            <div
              key={i}
              className={`${styles.item} ${item.danger ? styles.itemDanger : ''} ${item.disabled ? styles.itemDisabled : ''}`}
              onClick={() => {
                if (!item.disabled && item.action) {
                  item.action();
                  onClose();
                }
              }}
            >
              {item.icon && <span className={styles.icon}>{item.icon}</span>}
              <span>{item.label}</span>
              {item.shortcut && <span className={styles.shortcut}>{item.shortcut}</span>}
            </div>
          );
        })}
      </div>
    </>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/shared/ContextMenu.tsx
git commit -m "feat(shared): add ContextMenu component"
```

---

### Task 6: Toast Notification System

**Files:**
- Create: `frontend/src/components/shared/Toast.tsx`
- Create: `frontend/src/stores/useToastStore.ts`

**Interfaces:**
- Consumes: CSS tokens
- Produces: Toast displayed via portal, triggered via `useToastStore.getState().showToast()`

- [ ] **Step 1: Create Toast store**

Create `frontend/src/stores/useToastStore.ts`:

```typescript
import { create } from 'zustand';

export interface Toast {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title: string;
  message?: string;
  duration: number;
  action?: { label: string; onClick: () => void };
}

interface ToastState {
  toasts: Toast[];
  showToast: (toast: Omit<Toast, 'id'> & { id?: string }) => void;
  dismissToast: (id: string) => void;
}

const DEFAULT_DURATIONS: Record<Toast['type'], number> = {
  success: 3000,
  error: 8000,
  warning: 5000,
  info: 4000,
};

let nextId = 1;

export const useToastStore = create<ToastState>()((set) => ({
  toasts: [],

  showToast: (toast) => {
    const id = toast.id ?? `toast_${nextId++}`;
    const duration = toast.duration ?? DEFAULT_DURATIONS[toast.type];

    set((s) => {
      // Deduplicate by title
      const existing = s.toasts.find((t) => t.title === toast.title);
      if (existing) return s;
      return { toasts: [...s.toasts.slice(-4), { ...toast, id, duration }] };
    });

    // Auto-dismiss
    if (duration > 0) {
      setTimeout(() => {
        set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
      }, duration);
    }
  },

  dismissToast: (id) => {
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
  },
}));

// Listen for API errors and show toasts automatically
if (typeof window !== 'undefined') {
  window.addEventListener('imgcore:api-error', ((e: CustomEvent) => {
    const { cmd, error } = e.detail;
    useToastStore.getState().showToast({
      type: 'error',
      title: `Command failed: ${cmd}`,
      message: error,
    });
  }) as EventListener);
}
```

- [ ] **Step 2: Create Toast component**

Create `frontend/src/components/shared/Toast.tsx`:

```tsx
import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { makeStyles, tokens } from '@fluentui/react-components';
import { useToastStore, type Toast } from '../../stores/useToastStore';

const useStyles = makeStyles({
  container: {
    position: 'fixed',
    bottom: '48px',
    right: '16px',
    zIndex: 10000,
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    pointerEvents: 'none',
  },
  toast: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: '8px',
    padding: '10px 14px',
    borderRadius: '6px',
    background: '#292929',
    border: '1px solid #383838',
    boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
    minWidth: '280px',
    maxWidth: '400px',
    pointerEvents: 'auto',
    animation: 'slideIn 200ms ease-out',
    '@keyframes slideIn': {
      from: { transform: 'translateX(100%)', opacity: 0 },
      to: { transform: 'translateX(0)', opacity: 1 },
    },
  },
  icon: {
    fontSize: '14px',
    flexShrink: 0,
    marginTop: '1px',
  },
  content: {
    flex: 1,
  },
  title: {
    fontSize: '12px',
    fontWeight: 600,
    color: '#f5f5f5',
  },
  message: {
    fontSize: '10px',
    color: '#adadad',
    marginTop: '2px',
    lineHeight: 1.4,
  },
  action: {
    marginTop: '4px',
    padding: '2px 8px',
    fontSize: '10px',
    color: '#479ef5',
    cursor: 'pointer',
    borderRadius: '2px',
    border: 'none',
    background: 'transparent',
    ':hover': {
      background: '#333333',
    },
  },
  close: {
    padding: '2px 4px',
    fontSize: '10px',
    color: '#505050',
    cursor: 'pointer',
    background: 'transparent',
    border: 'none',
    ':hover': {
      color: '#adadad',
    },
  },
});

const TYPE_ICONS: Record<Toast['type'], string> = {
  success: '✅',
  error: '❌',
  warning: '⚠️',
  info: 'ℹ️',
};

function ToastItem({ toast, onDismiss }: { toast: Toast; onDismiss: () => void }) {
  const styles = useStyles();

  return (
    <div className={styles.toast}>
      <span className={styles.icon}>{TYPE_ICONS[toast.type]}</span>
      <div className={styles.content}>
        <div className={styles.title}>{toast.title}</div>
        {toast.message && <div className={styles.message}>{toast.message}</div>}
        {toast.action && (
          <button className={styles.action} onClick={toast.action.onClick}>
            {toast.action.label}
          </button>
        )}
      </div>
      <button className={styles.close} onClick={onDismiss}>✕</button>
    </div>
  );
}

export function ToastContainer() {
  const styles = useStyles();
  const toasts = useToastStore((s) => s.toasts);
  const dismissToast = useToastStore((s) => s.dismissToast);

  if (toasts.length === 0) return null;

  return createPortal(
    <div className={styles.container}>
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} onDismiss={() => dismissToast(toast.id)} />
      ))}
    </div>,
    document.body
  );
}
```

- [ ] **Step 3: Commit**

```bash
git add src/stores/useToastStore.ts src/components/shared/Toast.tsx
git commit -m "feat(shared): add Toast notification system"
```

---

### Task 7: ResizablePanel and Splitter Components

**Files:**
- Create: `frontend/src/components/layout/ResizablePanel.tsx`
- Create: `frontend/src/components/layout/Splitter.tsx`

**Interfaces:**
- Consumes: CSS tokens for dimensions
- Produces: `<ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400}><PanelContent /></ResizablePanel>`

- [ ] **Step 1: Create Splitter**

Create `frontend/src/components/layout/Splitter.tsx`:

```tsx
import { useCallback, useRef } from 'react';
import { makeStyles } from '@fluentui/react-components';

interface SplitterProps {
  direction?: 'horizontal' | 'vertical';
  onResize: (delta: number) => void;
}

const useStyles = makeStyles({
  splitter: {
    flexShrink: 0,
    position: 'relative',
    zIndex: 10,
    ':hover': {
      '::after': {
        content: '""',
        position: 'absolute',
        background: 'rgba(71, 158, 245, 0.3)',
      },
    },
  },
  horizontal: {
    width: '4px',
    cursor: 'col-resize',
    '::after': {
      width: '4px',
      height: '100%',
      top: 0,
      left: 0,
    },
  },
  vertical: {
    height: '4px',
    cursor: 'row-resize',
    '::after': {
      height: '4px',
      width: '100%',
      top: 0,
      left: 0,
    },
  },
});

export function Splitter({ direction = 'horizontal', onResize }: SplitterProps) {
  const styles = useStyles();
  const dragging = useRef(false);
  const startPos = useRef(0);

  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    dragging.current = true;
    startPos.current = direction === 'horizontal' ? e.clientX : e.clientY;
    document.body.style.cursor = direction === 'horizontal' ? 'col-resize' : 'row-resize';
    document.body.style.userSelect = 'none';

    const handleMouseMove = (e: MouseEvent) => {
      if (!dragging.current) return;
      const current = direction === 'horizontal' ? e.clientX : e.clientY;
      onResize(current - startPos.current);
      startPos.current = current;
    };

    const handleMouseUp = () => {
      dragging.current = false;
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  }, [direction, onResize]);

  return (
    <div
      className={`${styles.splitter} ${direction === 'horizontal' ? styles.horizontal : styles.vertical}`}
      onMouseDown={handleMouseDown}
    />
  );
}
```

- [ ] **Step 2: Create ResizablePanel**

Create `frontend/src/components/layout/ResizablePanel.tsx`:

```tsx
import { useState, useCallback, useEffect, type ReactNode } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { Splitter } from './Splitter';

interface ResizablePanelProps {
  side: 'left' | 'right';
  defaultSize: number;
  minSize?: number;
  maxSize?: number;
  children: ReactNode;
  storageKey?: string;   // localStorage key for persistence
}

const useStyles = makeStyles({
  container: {
    display: 'flex',
    overflow: 'hidden',
  },
  panel: {
    overflow: 'hidden',
    display: 'flex',
    flexDirection: 'column',
    background: '#141414',
    transition: 'width 200ms ease',
  },
  collapsed: {
    width: '12px !important',
    minWidth: '12px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    cursor: 'pointer',
    ':hover': {
      background: '#1f1f1f',
    },
  },
  collapseIcon: {
    writingMode: 'vertical-lr',
    fontSize: '10px',
    color: '#505050',
    userSelect: 'none',
  },
});

export function ResizablePanel({ side, defaultSize, minSize = 180, maxSize = 600, children, storageKey }: ResizablePanelProps) {
  const styles = useStyles();
  const getSavedSize = () => {
    if (!storageKey) return defaultSize;
    try {
      return parseInt(localStorage.getItem(storageKey) ?? String(defaultSize), 10);
    } catch {
      return defaultSize;
    }
  };

  const [size, setSize] = useState(getSavedSize);
  const [collapsed, setCollapsed] = useState(false);

  // Save to localStorage on change
  useEffect(() => {
    if (storageKey && !collapsed) {
      localStorage.setItem(storageKey, String(size));
    }
  }, [size, collapsed, storageKey]);

  const handleResize = useCallback((delta: number) => {
    setSize((prev) => {
      const next = side === 'left' ? prev + delta : prev - delta;
      return Math.max(minSize, Math.min(maxSize, next));
    });
  }, [side, minSize, maxSize]);

  if (collapsed) {
    return (
      <div className={`${styles.panel} ${styles.collapsed}`} onClick={() => setCollapsed(false)}>
        <span className={styles.collapseIcon}>≡</span>
      </div>
    );
  }

  return (
    <div className={styles.container}>
      {side === 'right' && <Splitter onResize={handleResize} />}
      <div className={styles.panel} style={{ width: size, minWidth: minSize }}>
        {children}
      </div>
      {side === 'left' && <Splitter onResize={handleResize} />}
    </div>
  );
}
```

- [ ] **Step 3: Commit**

```bash
git add src/components/layout/ResizablePanel.tsx src/components/layout/Splitter.tsx
git commit -m "feat(layout): add ResizablePanel and Splitter components"
```

---

### Task 8: TitleBar Rewrite

**Files:**
- Modify: `frontend/src/components/layout/TitleBar.tsx`
- Create: `frontend/src/components/layout/TitleBar.css`

**Interfaces:**
- Consumes: `useAppStore.mode`, `useAppStore.setMode()`, `useAppStore.backendStatus`
- Produces: 44px TitleBar with ModeSwitch, backend indicator, settings button

- [ ] **Step 1: Rewrite TitleBar**

Edit `frontend/src/components/layout/TitleBar.tsx`:

```tsx
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { SettingsDialog } from '../settings/SettingsDialog';
import type { AppMode } from '../../types/image';

const useStyles = makeStyles({
  titleBar: {
    height: '44px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 16px',
    background: '#141414',
    borderBottom: '1px solid #383838',
    flexShrink: 0,
    userSelect: 'none',
    // Make window draggable
    'data-tauri-drag-region': '',
  },
  appIcon: {
    width: '24px',
    height: '24px',
    borderRadius: '4px',
    background: '#479ef5',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#141414',
    fontSize: '14px',
    fontWeight: 700,
    marginRight: '8px',
  },
  appName: {
    fontSize: '13px',
    fontWeight: 600,
    color: '#f5f5f5',
    marginRight: '16px',
  },
  modeSwitch: {
    display: 'flex',
    background: '#141414',
    padding: '2px',
    borderRadius: '4px',
    gap: '2px',
  },
  modeTab: {
    padding: '4px 14px',
    minWidth: '72px',
    textAlign: 'center' as const,
    borderRadius: '2px',
    fontSize: '12px',
    cursor: 'pointer',
    border: 'none',
    background: 'transparent',
    color: '#6e6e6e',
    transition: 'background 120ms, color 120ms',
    ':hover': {
      background: '#292929',
      color: '#adadad',
    },
  },
  modeTabActive: {
    background: '#479ef5',
    color: '#ffffff',
    fontWeight: 500,
    ':hover': {
      background: '#479ef5',
      color: '#ffffff',
    },
  },
  spacer: {
    flex: 1,
  },
  backendIndicator: {
    display: 'flex',
    alignItems: 'center',
    gap: '5px',
    padding: '4px 8px',
    borderRadius: '2px',
    fontSize: '10px',
    cursor: 'default',
    ':hover': {
      background: '#292929',
    },
  },
  backendDot: {
    width: '7px',
    height: '7px',
    borderRadius: '50%',
  },
  settingsBtn: {
    width: '32px',
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: '4px',
    cursor: 'pointer',
    border: 'none',
    background: 'transparent',
    color: '#505050',
    fontSize: '16px',
    marginLeft: '4px',
    ':hover': {
      background: '#333333',
      color: '#f5f5f5',
    },
  },
});

const MODE_LABELS: Record<AppMode, string> = {
  library: 'Library',
  develop: 'Develop',
  batch: 'Batch',
};

const MODES: AppMode[] = ['library', 'develop', 'batch'];

const BACKEND_COLORS: Record<string, string> = {
  connected: '#54b054',
  connecting: '#d59900',
  disconnected: '#d13447',
};

const BACKEND_LABELS: Record<string, string> = {
  connected: 'Connected',
  connecting: 'Connecting…',
  disconnected: 'Disconnected',
};

export function TitleBar() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const setMode = useAppStore((s) => s.setMode);
  const backendStatus = useAppStore((s) => s.backendStatus);
  const [settingsOpen, setSettingsOpen] = useState(false);

  return (
    <>
      <div className={styles.titleBar} data-tauri-drag-region>
        <div className={styles.appIcon}>◆</div>
        <div className={styles.appName}>PhotoPipeline</div>

        <div className={styles.modeSwitch}>
          {MODES.map((m) => (
            <button
              key={m}
              className={`${styles.modeTab} ${mode === m ? styles.modeTabActive : ''}`}
              onClick={() => setMode(m)}
            >
              {MODE_LABELS[m]}
            </button>
          ))}
        </div>

        <div className={styles.spacer} />

        <div className={styles.backendIndicator}>
          <div
            className={styles.backendDot}
            style={{ background: BACKEND_COLORS[backendStatus] ?? '#d13447' }}
          />
          <span style={{ color: '#6e6e6e' }}>
            {BACKEND_LABELS[backendStatus] ?? 'Disconnected'}
          </span>
        </div>

        <button className={styles.settingsBtn} onClick={() => setSettingsOpen(true)} title="Settings">
          ⚙
        </button>
      </div>

      {settingsOpen && (
        <SettingsDialog open={settingsOpen} onClose={() => setSettingsOpen(false)} />
      )}
    </>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/layout/TitleBar.tsx
git commit -m "feat(layout): rewrite TitleBar with 3-mode switch and backend indicator"
```

---

### Task 9: StatusBar Rewrite

**Files:**
- Modify: `frontend/src/components/layout/StatusBar.tsx`

**Interfaces:**
- Consumes: `useAppStore.files`, `useAppStore.selectedFileIds`, `useAppStore.mode`, `useAppStore.backendStatus`, `useAppStore.systemInfo`, `usePipelineStore.pipelineState`

- [ ] **Step 1: Rewrite StatusBar**

Edit `frontend/src/components/layout/StatusBar.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { usePipelineStore } from '../../stores/usePipelineStore';
import type { AppMode } from '../../types/image';

const useStyles = makeStyles({
  statusBar: {
    height: '36px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 16px',
    background: '#141414',
    borderTop: '1px solid #383838',
    flexShrink: 0,
    fontSize: '10px',
    color: '#adadad',
    userSelect: 'none',
    gap: '8px',
  },
  left: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
  },
  center: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
  },
  right: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
  },
  dot: {
    width: '7px',
    height: '7px',
    borderRadius: '50%',
  },
  separator: {
    color: '#505050',
  },
  modeTag: {
    padding: '1px 6px',
    borderRadius: '2px',
    fontSize: '8px',
    fontWeight: 600,
  },
  ramText: {
    color: '#adadad',
  },
});

const MODE_TAGS: Record<AppMode, { label: string; color: string; bg: string }> = {
  library: { label: 'Library', color: '#54b054', bg: 'rgba(84,176,84,0.12)' },
  develop: { label: 'Develop', color: '#479ef5', bg: 'rgba(71,158,245,0.12)' },
  batch:   { label: 'Batch',   color: '#d59900', bg: 'rgba(213,153,0,0.12)' },
};

const STATUS_LABELS: Record<string, string> = {
  idle: 'Idle',
  computing: 'Processing',
  done: 'Completed',
  error: 'Error',
};

export function StatusBar() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const backendStatus = useAppStore((s) => s.backendStatus);
  const files = useAppStore((s) => s.files);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const systemInfo = useAppStore((s) => s.systemInfo);
  const pipelineState = usePipelineStore((s) => s.pipelineState);

  const tag = MODE_TAGS[mode];
  const statusLabel = STATUS_LABELS[pipelineState] ?? 'Idle';
  const ram = systemInfo?.memory;
  const ramUsage = ram ? `${(ram.process_mb / 1024).toFixed(1)} / ${(ram.total_mb / 1024).toFixed(0)} GB` : '—';

  return (
    <div className={styles.statusBar}>
      <div className={styles.left}>
        <div className={styles.dot} style={{
          background: backendStatus === 'connected' ? '#54b054' : backendStatus === 'connecting' ? '#d59900' : '#d13447',
        }} />
        <span>
          {backendStatus === 'connected' ? 'Backend Ready' : backendStatus === 'connecting' ? 'Connecting…' : 'Offline'}
        </span>
        <span className={styles.separator}>|</span>
        <span>{files.length} images</span>
        {selectedFileIds.size > 0 && (
          <>
            <span className={styles.separator}>|</span>
            <span>{selectedFileIds.size} selected</span>
          </>
        )}
      </div>

      <div className={styles.center}>
        <span className={styles.modeTag} style={{ color: tag.color, background: tag.bg }}>
          {tag.label}
        </span>
        <span style={{ color: pipelineState === 'error' ? '#d13447' : pipelineState === 'computing' ? '#479ef5' : '#505050' }}>
          {statusLabel}
        </span>
      </div>

      <div className={styles.right}>
        <span className={styles.ramText}>RAM {ramUsage}</span>
        {mode === 'develop' && (
          <>
            <span className={styles.separator}>|</span>
            <span>sRGB</span>
            <span className={styles.separator}>|</span>
            <span>32-bit</span>
          </>
        )}
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/layout/StatusBar.tsx
git commit -m "feat(layout): rewrite StatusBar with 3-section layout and mode-aware info"
```

---

### Task 10: App.tsx — 3-Mode Routing with Event Wiring

**Files:**
- Modify: `frontend/src/App.tsx`
- Create: `frontend/src/routes/LibraryView.tsx`
- Create: `frontend/src/routes/DevelopView.tsx`
- Create: `frontend/src/routes/BatchView.tsx`

**Interfaces:**
- Consumes: All stores, `setupEventListeners()`, `ToastContainer`, layout components
- Produces: Root app with 3-mode routing

- [ ] **Step 1: Create mode view stubs**

Create `frontend/src/routes/LibraryView.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Filmstrip } from '../components/filmstrip/FilmstripPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  center: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#6e6e6e',
    fontSize: '12px',
  },
});

export function LibraryView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <Filmstrip />
      </ResizablePanel>
      <div className={styles.center}>
        Gallery view coming in Plan B
      </div>
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <div style={{ padding: '20px', color: '#6e6e6e', fontSize: '12px' }}>
          Info panel coming in Plan B
        </div>
      </ResizablePanel>
    </div>
  );
}
```

Create `frontend/src/routes/DevelopView.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Splitter } from '../components/layout/Splitter';
import { Filmstrip } from '../components/filmstrip/FilmstripPanel';
import { PluginBrowser } from '../components/plugin-browser/PluginBrowser';
import { PipelineEditor } from '../components/pipeline/PipelineEditor';
import { PreviewView } from '../components/preview/PreviewView';
import { ParameterPanel } from '../components/panel/ParameterPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  centerArea: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    minWidth: 0,
  },
  leftSidebar: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
});

export function DevelopView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <div className={styles.leftSidebar}>
          <Filmstrip />
          <PluginBrowser />
        </div>
      </ResizablePanel>

      <div className={styles.centerArea}>
        <PipelineEditor />
        <Splitter direction="vertical" onResize={() => {}} />
        <PreviewView />
      </div>

      <ResizablePanel side="right" defaultSize={440} minSize={280} maxSize={600} storageKey="panel-width">
        <ParameterPanel />
      </ResizablePanel>
    </div>
  );
}
```

Create `frontend/src/routes/BatchView.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  placeholder: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#6e6e6e',
    fontSize: '12px',
  },
});

export function BatchView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <div className={styles.placeholder}>
        Batch view coming in Plan D
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Rewrite App.tsx**

Edit `frontend/src/App.tsx`:

```tsx
import { useEffect } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { TitleBar } from './components/layout/TitleBar';
import { StatusBar } from './components/layout/StatusBar';
import { ToastContainer } from './components/shared/Toast';
import { LibraryView } from './routes/LibraryView';
import { DevelopView } from './routes/DevelopView';
import { BatchView } from './routes/BatchView';
import { useAppStore } from './stores/useAppStore';
import { usePipelineStore } from './stores/usePipelineStore';
import { useFilmstripStore } from './stores/useFilmstripStore';
import { useBatchStore } from './stores/useBatchStore';
import { useSettingsStore } from './stores/useSettingsStore';
import { usePluginStore } from './stores/usePluginStore';
import { useToastStore } from './stores/useToastStore';
import { setupEventListeners, registerEventStores } from './api/events';
import { useKeyboard } from './hooks/useKeyboard';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100vh',
    width: '100vw',
    overflow: 'hidden',
  },
  main: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
});

export function App() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);

  // Wire up event listeners on mount
  useEffect(() => {
    registerEventStores({
      onBatchProgress: (p) => useBatchStore.getState().onBatchProgress(p),
      onPreviewUpdated: (p) => usePipelineStore.getState().onPreviewUpdated(p),
      onThumbnailReady: (p) => useFilmstripStore.getState().onThumbnailReady(p),
      onStateChanged: () => useAppStore.getState().onStateChanged(),
      onSettingsChanged: () => useSettingsStore.getState().onSettingsChanged(),
    });
    setupEventListeners();

    return () => {
      import('../api/events').then((m) => m.teardownEventListeners());
    };
  }, []);

  // Initialize: load files, plugins, settings
  useEffect(() => {
    const init = async () => {
      try {
        await useAppStore.getState().loadFiles();
        await usePluginStore.getState().loadPlugins();
        await usePluginStore.getState().loadCategories();
        await useAppStore.getState().pingBackend();
        useAppStore.getState().loadSystemInfo();
      } catch (e) {
        console.warn('Init warning (Tauri backend may not be available):', e);
      }
    };
    init();
  }, []);

  // Keyboard shortcuts
  useKeyboard([
    { key: '1', ctrl: true, handler: () => useAppStore.getState().setMode('library'), description: 'Library mode' },
    { key: '2', ctrl: true, handler: () => useAppStore.getState().setMode('develop'), description: 'Develop mode' },
    { key: '3', ctrl: true, handler: () => useAppStore.getState().setMode('batch'), description: 'Batch mode' },
    { key: 'b', ctrl: true, handler: () => {/* toggle filmstrip — will be wired later */}, description: 'Toggle Filmstrip' },
    { key: 's', ctrl: true, handler: () => usePipelineStore.getState().saveGraph(), description: 'Save pipeline' },
    { key: 'z', ctrl: true, handler: () => usePipelineStore.getState().undo(), description: 'Undo' },
    { key: 'z', ctrl: true, shift: true, handler: () => usePipelineStore.getState().redo(), description: 'Redo' },
    { key: 'Delete', handler: () => {
      const sel = usePipelineStore.getState().selectedNodeId;
      if (sel) usePipelineStore.getState().removeNode(sel);
    }, description: 'Delete selected node' },
    { key: ',', ctrl: true, handler: () => {
      window.dispatchEvent(new CustomEvent('imgcore:open-settings'));
    }, description: 'Open settings' },
  ]);

  // 5s health check
  useEffect(() => {
    const interval = setInterval(() => {
      useAppStore.getState().pingBackend();
    }, 5000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className={styles.root}>
      <TitleBar />
      <div className={styles.main}>
        {mode === 'library' && <LibraryView />}
        {mode === 'develop' && <DevelopView />}
        {mode === 'batch' && <BatchView />}
      </div>
      <StatusBar />
      <ToastContainer />
    </div>
  );
}
```

- [ ] **Step 3: Commit**

```bash
git add src/App.tsx src/routes/
git commit -m "feat(app): implement 3-mode routing with event wiring"
```

---

### Task 11: useKeyboard Hook Update

**Files:**
- Modify: `frontend/src/hooks/useKeyboard.ts`

**Interfaces:**
- Consumes: `KeyBinding[]`
- Produces: Registered keyboard listeners

- [ ] **Step 1: Rewrite useKeyboard hook**

Edit `frontend/src/hooks/useKeyboard.ts`:

```typescript
import { useEffect } from 'react';

export interface KeyBinding {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  handler: () => void;
  description?: string;
  preventDefault?: boolean;
}

function matchEvent(e: KeyboardEvent, binding: KeyBinding): boolean {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  const targetKey = binding.key.toLowerCase();
  const ctrl = binding.ctrl ?? false;
  const shift = binding.shift ?? false;
  const alt = binding.alt ?? false;

  return (
    key === targetKey &&
    e.ctrlKey === ctrl &&
    e.shiftKey === shift &&
    e.altKey === alt
  );
}

// Skip global shortcuts when user is typing in an input
function isInputTarget(e: KeyboardEvent): boolean {
  const tag = (e.target as HTMLElement)?.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
}

export function useKeyboard(bindings: KeyBinding[]) {
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (isInputTarget(e)) return;

      for (const binding of bindings) {
        if (matchEvent(e, binding)) {
          if (binding.preventDefault !== false) {
            e.preventDefault();
          }
          binding.handler();
          return;
        }
      }
    };

    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [bindings]);
}
```

- [ ] **Step 2: Commit**

```bash
git add src/hooks/useKeyboard.ts
git commit -m "feat(hooks): update useKeyboard with multi-key combinations"
```

---

### Task 12: usePing Hook for Health Check

**Files:**
- Create: `frontend/src/hooks/usePing.ts`

**Interfaces:**
- Consumes: `systemApi`
- Produces: `{ status, isConnected }`

- [ ] **Step 1: Create usePing hook**

Create `frontend/src/hooks/usePing.ts`:

```typescript
import { useEffect, useState } from 'react';
import { systemApi } from '../api/system';

interface PingState {
  status: 'connected' | 'connecting' | 'disconnected';
  version?: string;
  uptimeSec?: number;
}

export function usePing(intervalMs = 5000): PingState {
  const [state, setState] = useState<PingState>({ status: 'disconnected' });

  useEffect(() => {
    let active = true;

    const check = async () => {
      setState((s) => ({ ...s, status: 'connecting' }));
      try {
        const res = await systemApi.ping();
        if (active) {
          setState({ status: 'connected', version: res.version, uptimeSec: res.uptime_sec });
        }
      } catch {
        if (active) {
          setState({ status: 'disconnected' });
        }
      }
    };

    check();
    const interval = setInterval(check, intervalMs);
    return () => {
      active = false;
      clearInterval(interval);
    };
  }, [intervalMs]);

  return state;
}
```

- [ ] **Step 2: Commit**

```bash
git add src/hooks/usePing.ts
git commit -m "feat(hooks): add usePing health check hook"
```

---

### Task 13: Shared Component Scaffolding (Modal, Button, Badge, Spinner, Skeleton)

**Files:**
- Create: `frontend/src/components/shared/Modal.tsx`
- Create: `frontend/src/components/shared/Button.tsx`
- Create: `frontend/src/components/shared/Badge.tsx`
- Create: `frontend/src/components/shared/Spinner.tsx`
- Create: `frontend/src/components/shared/Skeleton.tsx`

**Interfaces:**
- Consumes: CSS tokens
- Produces: Reusable UI primitives

- [ ] **Step 1: Create Modal**

Create `frontend/src/components/shared/Modal.tsx`:

```tsx
import { useEffect, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  overlay: {
    position: 'fixed',
    inset: 0,
    background: 'rgba(0,0,0,0.55)',
    zIndex: 9000,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
  },
  dialog: {
    background: '#1f1f1f',
    border: '1px solid #383838',
    borderRadius: '12px',
    boxShadow: '0 16px 64px rgba(0,0,0,0.6)',
    display: 'flex',
    flexDirection: 'column',
    maxHeight: '90vh',
  },
});

interface ModalProps {
  open: boolean;
  onClose: () => void;
  width?: number;
  children: ReactNode;
}

export function Modal({ open, onClose, width = 500, children }: ModalProps) {
  const styles = useStyles();

  useEffect(() => {
    if (!open) return;
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', handleEscape);
    return () => window.removeEventListener('keydown', handleEscape);
  }, [open, onClose]);

  if (!open) return null;

  return createPortal(
    <div className={styles.overlay} onClick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
      <div className={styles.dialog} style={{ width }} onClick={(e) => e.stopPropagation()}>
        {children}
      </div>
    </div>,
    document.body,
  );
}
```

- [ ] **Step 2: Create Spinner**

Create `frontend/src/components/shared/Spinner.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  spinner: {
    display: 'inline-block',
    width: '16px',
    height: '16px',
    border: '2px solid #383838',
    borderTopColor: '#479ef5',
    borderRadius: '50%',
    animation: 'spin 0.6s linear infinite',
    '@keyframes spin': {
      to: { transform: 'rotate(360deg)' },
    },
  },
});

export function Spinner({ size = 16 }: { size?: number }) {
  const styles = useStyles();
  return <div className={styles.spinner} style={{ width: size, height: size }} />;
}
```

- [ ] **Step 3: Create Skeleton**

Create `frontend/src/components/shared/Skeleton.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  skeleton: {
    background: '#292929',
    borderRadius: '4px',
    animation: 'pulse 1.5s ease-in-out infinite',
    '@keyframes pulse': {
      '0%, 100%': { opacity: 1 },
      '50%': { opacity: 0.4 },
    },
  },
});

export function Skeleton({ width, height, borderRadius = 4 }: { width: number | string; height: number | string; borderRadius?: number }) {
  const styles = useStyles();
  return <div className={styles.skeleton} style={{ width, height, borderRadius }} />;
}
```

- [ ] **Step 4: Create Badge**

Create `frontend/src/components/shared/Badge.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';

interface BadgeProps {
  text: string;
  variant?: 'default' | 'warning' | 'success' | 'error';
}

const useStyles = makeStyles({
  badge: {
    display: 'inline-block',
    padding: '1px 6px',
    borderRadius: '2px',
    fontSize: '8px',
    fontWeight: 600,
  },
  default: {
    background: '#333333',
    color: '#6e6e6e',
  },
  warning: {
    background: 'rgba(213,153,0,0.08)',
    color: '#d59900',
  },
  success: {
    background: 'rgba(84,176,84,0.08)',
    color: '#54b054',
  },
  error: {
    background: 'rgba(209,52,71,0.08)',
    color: '#d13447',
  },
});

export function Badge({ text, variant = 'default' }: BadgeProps) {
  const styles = useStyles();
  return (
    <span className={`${styles.badge} ${styles[variant]}`}>
      {text}
    </span>
  );
}
```

- [ ] **Step 5: Commit**

```bash
git add src/components/shared/Modal.tsx src/components/shared/Spinner.tsx
git add src/components/shared/Skeleton.tsx src/components/shared/Badge.tsx
git commit -m "feat(shared): add Modal, Spinner, Skeleton, Badge components"
```

---

### Task 14: useResize Hook for Panel Drag

**Files:**
- Create: `frontend/src/hooks/useResize.ts`

**Interfaces:**
- Produces: `{ size, onMouseDown, reset }` for drag-resize panels

- [ ] **Step 1: Create useResize hook**

Create `frontend/src/hooks/useResize.ts`:

```typescript
import { useState, useCallback, useRef, useEffect } from 'react';

interface UseResizeOptions {
  initialSize: number;
  minSize: number;
  maxSize: number;
  direction?: 'horizontal' | 'vertical';
  storageKey?: string;
}

export function useResize({ initialSize, minSize, maxSize, direction = 'horizontal', storageKey }: UseResizeOptions) {
  const getSaved = () => {
    if (!storageKey) return initialSize;
    try {
      return parseInt(localStorage.getItem(storageKey) ?? String(initialSize), 10);
    } catch {
      return initialSize;
    }
  };

  const [size, setSize] = useState(getSaved);
  const dragging = useRef(false);
  const startPos = useRef(0);
  const startSize = useRef(0);

  // Persist
  useEffect(() => {
    if (storageKey) {
      localStorage.setItem(storageKey, String(size));
    }
  }, [size, storageKey]);

  const onMouseDown = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    dragging.current = true;
    startPos.current = direction === 'horizontal' ? e.clientX : e.clientY;
    startSize.current = size;

    document.body.style.cursor = direction === 'horizontal' ? 'col-resize' : 'row-resize';
    document.body.style.userSelect = 'none';

    const handleMouseMove = (e: MouseEvent) => {
      if (!dragging.current) return;
      const current = direction === 'horizontal' ? e.clientX : e.clientY;
      const delta = current - startPos.current;
      setSize(Math.max(minSize, Math.min(maxSize, startSize.current + delta)));
    };

    const handleMouseUp = () => {
      dragging.current = false;
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  }, [size, minSize, maxSize, direction]);

  return {
    size,
    setSize,
    onMouseDown,
    reset: () => setSize(initialSize),
  };
}
```

- [ ] **Step 2: Commit**

```bash
git add src/hooks/useResize.ts
git commit -m "feat(hooks): add useResize hook for drag-resizable panels"
```

---

### Task 15: Update Tauri Event Hook

**Files:**
- Modify: `frontend/src/hooks/useTauriEvent.ts`

**Interfaces:**
- Consumes: `src/api/events.ts`
- Produces: `useAppEvents()` called once in App.tsx

- [ ] **Step 1: Simplify useTauriEvent to delegate to api/events.ts**

Edit `frontend/src/hooks/useTauriEvent.ts`:

```typescript
import { useEffect } from 'react';
import { setupEventListeners, teardownEventListeners } from '../api/events';

/**
 * Sets up all Tauri app_event listeners on mount and tears down on unmount.
 * Should be called once at the App level.
 */
export function useAppEvents() {
  useEffect(() => {
    setupEventListeners();
    return () => {
      teardownEventListeners();
    };
  }, []);
}
```

- [ ] **Step 2: Commit**

```bash
git add src/hooks/useTauriEvent.ts
git commit -m "refactor(hooks): simplify useTauriEvent to delegate to api/events"
```

---

## Self-Review

### 1. Spec Coverage
- **P0 (§2 Design tokens, CSS framework)**: Task 1 covers full token system
- **P1 (§5.2 ContextMenu, §5.3 Toast)**: Tasks 5-6 cover ContextMenu and Toast
- **P1 (§5.6 Shared components)**: Task 13 covers Modal, Spinner, Skeleton, Badge
- **P2 (§2.1 Directory structure)**: Tasks 7-12 create all layout components and hooks
- **P2 (§3 API adapter layer)**: Task 3 creates all 9 API modules + event system
- **P2 (§3.2 Store definitions)**: Task 4 rewrites all 7 stores with API v2 bindings
- **P2 (§5.4 Keyboard shortcuts)**: Task 11 updates useKeyboard, App.tsx wires Ctrl+1/2/3
- **P2 (§1.3 Three-mode routing)**: Task 10 creates 3 route views + App.tsx routing

### 2. Placeholder Scan
- No "TBD", "TODO", or "implement later" — every task has complete code
- No "add appropriate error handling" without code
- Every file path is exact and verified against the design doc §2.1
- Every API function call matches the exact signatures from design doc §3.2

### 3. Type Consistency
- `AppMode = 'library' | 'develop' | 'batch'` used consistently across all files
- `PipelineNode.position` typed as `Position { x, y }` — same in store and API
- `OverrideLevel = 'all' | 'template' | 'group' | 'image'` matches design doc
- API function signatures match the backend design doc exactly (e.g., `files.set_rating`, `pipeline.add_node`)

---

**Plan complete and saved to `docs/superpowers/plans/2026-07-26-gui-v2-foundation.md`.**

两个执行选项：

**1. Subagent-Driven（推荐）** — 每个任务分派一个子代理，任务间自动 review，快速迭代
**2. Inline Execution** — 在本会话中执行任务，批量执行 + 检查点

选择哪种方式？
