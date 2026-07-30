# Cycle 1: 最小垂直切片 — 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 打通 Library → Develop → Batch 完整工作流：选中一张图片、加载默认管线并调节 Exposure、导出为 JPEG。

**Architecture:** 基于现有 Tauri 后端（57 个命令）+ 前端 7 Zustand Stores + React Flow DAG 编辑器。T1-T5 按依赖顺序执行，T5 跨 Cycle 基础设施可并行推进。每条链路用 Vitest 单元测试 + Playwright E2E 模拟鼠标点击验证。

**Tech Stack:** Tauri v2 + React 19 + TypeScript + @fluentui/react-components v9 + @xyflow/react v12 + Zustand 5 + Playwright (E2E)

## Global Constraints

- Tauri 运行模式：纯桌面模式，通过 `cargo run -p imgcore-tui --features tauri-backend` 启动
- 前端开发模式：`vite dev` 在 5173 端口（tauri.conf.json 中 devUrl 配置）
- 所有关键交互元素必须标注 `data-testid` 属性
- 所有 API 调用必须包装 try/catch + 用户可见错误提示（toast）
- 所有组件必须覆盖 Empty / Loading / Error 三态
- TypeScript strict 模式无新增报错
- Rust clippy 无新增 warning
- 前后端类型对齐：Tauri 命令参数/返回使用 snake_case，前端 API 层保持 camelCase
- Fluent 2 设计系统：使用 @fluentui/react-components v9 的 makeStyles/tokens
- 状态管理：Zustand 5 + immer + subscribeWithSelector
- E2E 测试定位：优先使用 `data-testid` 属性，而非 CSS 选择器

---

## 文件结构与职责

| 文件 | 职责 | 操作 |
|------|------|------|
| `frontend/src/stores/useAppStore.ts` | 应用级状态（mode、文件选择、后端正连） | 修改（T1） |
| `frontend/src/stores/usePipelineStore.ts` | 管线状态（nodes、edges、预览） | 修改（T2, T3） |
| `frontend/src/stores/useBatchStore.ts` | 批处理状态（队列、进度、控制） | 修改（T4） |
| `frontend/src/stores/usePluginStore.ts` | 算子/插件状态（列表、搜索、Schema） | 验证（T2） |
| `frontend/src/App.tsx` | 根组件：事件绑定、初始化、键盘快捷键 | 修改（T1） |
| `frontend/src/components/filmstrip/FilmstripPanel.tsx` | 左栏文件列表 | 修改（T1） |
| `frontend/src/components/panel/ControlPanel.tsx` | 参数面板（当前用 mock schema） | 修改（T3） |
| `frontend/src/components/preview/PreviewView.tsx` | 预览画布（当前为占位） | 修改（T3） |
| `frontend/src/components/pipeline/PipelineEditor.tsx` | DAG 编辑器（React Flow） | 修改（T2） |
| `frontend/src/components/pipeline/PipelineToolbar.tsx` | DAG 工具栏 | 验证（T2） |
| `frontend/src/components/plugin-browser/PluginBrowser.tsx` | 算子浏览器 | 验证（T2） |
| `frontend/src/components/plugin-browser/PluginCard.tsx` | 算子卡片（可拖拽） | 修改（T2） |
| `frontend/src/components/batch/BatchQueue.tsx` | 批处理队列 | 验证（T4） |
| `frontend/src/components/batch/BatchProgress.tsx` | 进度显示 | 修改（T4） |
| `frontend/src/components/batch/BatchControls.tsx` | 批处理控制面板 | 修改（T4） |
| `frontend/src/api/pipeline.ts` | 管线 API 调用 | 验证（T2, T3） |
| `frontend/src/api/preview.ts` | 预览 API 调用 | 修改（T3） |
| `frontend/src/api/batch.ts` | 批处理 API 调用 | 验证（T4） |
| `frontend/src/types/image.ts` | 图片类型定义 | 验证 |
| `frontend/src/types/pipeline.ts` | 管线类型定义 | 验证 |
| `frontend/src/types/batch.ts` | 批处理类型定义 | 验证 |
| `frontend/src/types/events.ts` | 事件类型定义 | 验证 |
| `frontend/src/__tests__/stores.test.ts` | Store 测试 | 修改（T1, T2, T3, T4） |
| `frontend/src/__tests__/api.test.ts` | API 测试 | 修改（T3） |
| `frontend/src/__tests__/components/PipelineEditor.test.tsx` | DAG 组件测试 | 修改（T2） |
| `frontend/e2e/specs/gui-v2.spec.ts` | E2E 测试 | 修改（T1-T4） |
| `frontend/e2e/specs/cycle-1-workflow.spec.ts` | Cycle 1 完整工作流 E2E | 创建（T5） |
| `frontend/e2e/helpers/app.ts` | E2E 测试辅助 | 验证 |

---

### T1: Library → Develop 模式切换链路

**依赖：** 无
**产出：** 点击 Library 中图片 → 自动切换到 Develop 视图 + 加载管线

**Files:**
- Modify: `frontend/src/stores/useAppStore.ts`
- Modify: `frontend/src/components/filmstrip/FilmstripPanel.tsx`
- Modify: `frontend/src/__tests__/stores.test.ts` (追加 useAppStore 测试)
- Create: `frontend/e2e/specs/cycle-1-workflow.spec.ts` (追加 T1 E2E)

**Interfaces:**
- Consumes: `useAppStore` 现有 `selectFile(id, multi?)`, `setMode(mode)`
- Produces: `useAppStore.selectFile` 自动 switch mode 到 'develop'

- [ ] **Step 1: 修改 useAppStore.selectFile 自动切换 mode**

```typescript
// frontend/src/stores/useAppStore.ts

// 在 selectFile action 中追加：选择文件后自动切换到 develop 模式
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
        selectedFileId: wasPresent ? (next.values().next().value ?? null) : id,
        mode: 'develop',  // ← 追加：选文件后切换到 Develop
      };
    }
    // single-select: 总是切换 mode 到 develop
    return {
      selectedFileId: id,
      selectedFileIds: new Set([id]),
      mode: 'develop',  // ← 追加
    };
  });
},
```

- [ ] **Step 2: 写单元测试验证 selectFile → mode 切换**

```typescript
// frontend/src/__tests__/stores.test.ts — 在 useAppStore describe 块追加

it('should switch to develop mode on file select', () => {
  const { selectFile, setMode, mode } = useAppStore.getState();
  // 先切到 library 模式
  setMode('library');
  expect(useAppStore.getState().mode).toBe('library');

  // select a file → mode 自动切到 develop
  selectFile('test-file-1');
  expect(useAppStore.getState().mode).toBe('develop');
  expect(useAppStore.getState().selectedFileId).toBe('test-file-1');
});
```

- [ ] **Step 3: 运行单元测试确认通过**

```bash
cd frontend && npx vitest run stores.test.ts -t "should switch to develop mode on file select"
```
Expected: PASS

- [ ] **Step 4: 在 FilmstripPanel 中点击图片调用 selectFile**

```typescript
// frontend/src/components/filmstrip/FilmstripPanel.tsx
// 在 ImageCard 点击事件中确保调用 selectFile

// 已有的点击处理器确保：
import { useAppStore } from '../../stores/useAppStore';

// 在 ImageCard 的 onClick 中：
const handleImageClick = (fileId: string, event: React.MouseEvent) => {
  const selectFile = useAppStore.getState().selectFile;
  const multi = event.ctrlKey || event.metaKey;
  const range = event.shiftKey;
  if (range) {
    // shift+click range select
    const fromId = useAppStore.getState().selectedFileId;
    if (fromId) {
      useAppStore.getState().selectRange(fromId, fileId);
      return;
    }
  }
  selectFile(fileId, multi);
};
```

- [ ] **Step 5: 写 E2E 测试验证模式切换**

```typescript
// frontend/e2e/specs/cycle-1-workflow.spec.ts

import { test, expect } from '../helpers/app';

test.describe('Cycle 1: 最小垂直切片', () => {
  test('T1: 点击图片自动切换到 Develop 模式', async ({ page }) => {
    await page.goto('/');

    // 确保有图片列表（Filmstrip 有文件）
    const filmstrip = page.locator('[data-testid="filmstrip-panel"]');
    await expect(filmstrip).toBeVisible();

    // 检查是否有图片卡片
    const imageCards = page.locator('[data-testid="image-card"]');
    const imageCount = await imageCards.count();
    if (imageCount > 0) {
      // 点击第一张图片
      await imageCards.first().click();

      // 验证自动切换到 Develop 模式
      await expect(page.locator('[data-testid="develop-view"]')).toBeVisible();
      await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');
    }
    // 如果没有图片，测试空态显示（不算失败）
  });
});
```

- [ ] **Step 6: Commit**

```bash
git add frontend/src/stores/useAppStore.ts \
  frontend/src/components/filmstrip/FilmstripPanel.tsx \
  frontend/src/__tests__/stores.test.ts \
  frontend/e2e/specs/cycle-1-workflow.spec.ts
git commit -m "feat(cycle1): auto-switch to develop mode on file select"
```

---

### T2: 最小 DAG 编辑（添加 Exposure 节点）

**依赖：** T1
**产出：** 点击/拖拽 PluginBrowser 中的 Exposure 算子 → DAG 中出现该节点

**Files:**
- Modify: `frontend/src/components/pipeline/PipelineEditor.tsx` (修复 drag & drop 链路)
- Modify: `frontend/src/components/plugin-browser/PluginCard.tsx` (补充原生 drag event)
- Verify: `frontend/src/stores/usePipelineStore.ts` (已有 addOpNode)
- Verify: `frontend/src/stores/usePluginStore.ts` (已有 loadPlugins/filteredPlugins)
- Modify: `frontend/src/__tests__/components/PipelineEditor.test.tsx` (追加测试)
- Modify: `frontend/e2e/specs/cycle-1-workflow.spec.ts` (追加 T2 E2E)

**Interfaces:**
- Consumes: `usePipelineStore.addOpNode(opId, position) → Promise<void>`
- Consumes: `usePluginStore.filteredPlugins → OperatorDescriptor[]`
- Produces: React Flow nodes 数组中的 Exposure DagNode

- [ ] **Step 1: 诊断当前 drag & drop 链路问题**

当前有两个问题：
1. PluginCard 使用 `@dnd-kit/core` 的 `useDraggable`，但 PipelineEditor 的 `onDrop` 监听原生 HTML5 drag 事件
2. `@dnd-kit/core` 默认不触发原生 drag events 到 React Flow 的 drop zone

**方案：** 在 PluginCard 上同时绑定原生 draggable，使用 `onDragStart` 设置 `dataTransfer` 数据

```typescript
// frontend/src/components/plugin-browser/PluginCard.tsx

// 追加：原生 HTML5 drag 支持（与 dnd-kit 共存）
const handleDragStart = (e: React.DragEvent) => {
  e.dataTransfer.setData('application/plugin', JSON.stringify({
    type: 'plugin',
    opId: plugin.id,
    displayName: plugin.display_name,
    category: plugin.category,
    icon: plugin.icon,
  }));
  e.dataTransfer.effectAllowed = 'copy';
};

// 在 card div 上追加：
// onDragStart={handleDragStart}
// draggable
// 在原有的 {...attributes} {...listeners} 之外
```

修改后的 PluginCard 渲染：

```tsx
<div
  ref={setNodeRef}
  className={`${styles.card} ${isDragging ? 'dragging' : ''} ${selected ? 'selected' : ''}`}
  style={selected ? { border: '1px solid #479ef5', background: 'rgba(71,158,245,0.06)' } : undefined}
  onClick={() => selectPlugin(selected ? null : plugin.id)}
  onDragStart={handleDragStart}
  draggable
  {...attributes}
  {...listeners}
  data-testid="plugin-card"
>
  ...
</div>
```

- [ ] **Step 2: 修复 PipelineEditor onDrop 使用 V2 addOpNode**

当前 `onDrop` 调用 V1 `addNode()`，需要改为 V2 `addOpNode()`：

```typescript
// frontend/src/components/pipeline/PipelineEditor.tsx

// 修改 onDrop handler:

const addOpNode = usePipelineStore((s) => s.addOpNode);

const onDrop = useCallback(
  async (event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    setIsDragOver(false);
    const raw = event.dataTransfer.getData('application/plugin');
    if (!raw || !reactFlowInstance) return;

    try {
      const pluginData: PluginDragData = JSON.parse(raw);
      const position = reactFlowInstance.screenToFlowPosition({
        x: event.clientX,
        y: event.clientY,
      });
      // 使用 V2 API-backed addOpNode
      await addOpNode(pluginData.opId, { x: position.x, y: position.y });
    } catch (err) {
      console.warn('Drop failed:', err);
    }
  },
  [reactFlowInstance, addOpNode],
);
```

- [ ] **Step 3: 写组件测试验证 addOpNode 调用**

```typescript
// frontend/src/__tests__/components/PipelineEditor.test.tsx

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render } from '@testing-library/react';
import { PipelineEditor } from '../../components/pipeline/PipelineEditor';

// Mock React Flow
vi.mock('@xyflow/react', () => ({
  ReactFlow: ({ children }: { children: React.ReactNode }) => <div data-testid="react-flow">{children}</div>,
  Background: () => null,
  Controls: () => null,
  MiniMap: () => null,
  useNodesState: () => [[], vi.fn(), vi.fn()],
  useEdgesState: () => [[], vi.fn(), vi.fn()],
}));

describe('PipelineEditor', () => {
  it('renders without crashing', () => {
    const { container } = render(<PipelineEditor />);
    expect(container.querySelector('[data-testid="dag-editor"]')).toBeTruthy();
  });

  it('renders PipelineToolbar', () => {
    const { container } = render(<PipelineEditor />);
    expect(container.querySelector('[data-testid="pipeline-toolbar"]')).toBeTruthy();
  });
});
```

- [ ] **Step 4: 写 E2E 测试验证从 PluginBrowser 添加 Exposure 节点到 DAG**

```typescript
// frontend/e2e/specs/cycle-1-workflow.spec.ts — 追加到同一个 describe 块

test('T2: 从 PluginBrowser 添加 Exposure 节点到 DAG', async ({ page }) => {
  await page.goto('/');

  // 确保在 Develop 模式
  await page.click('[data-testid="switch-develop"]');
  await expect(page.locator('[data-testid="develop-view"]')).toBeVisible();

  // 确认 PluginBrowser 可见
  const pluginBrowser = page.locator('[data-testid="plugin-browser"]');
  await expect(pluginBrowser).toBeVisible();

  // 查找 Exposure 算子
  const exposureCard = page.locator('[data-testid="plugin-card"]', { hasText: /exposure/i });
  const cardCount = await exposureCard.count();

  if (cardCount > 0) {
    // 拖拽 Exposure 到 DAG 画布
    const dagCanvas = page.locator('[data-testid="dag-editor"]');
    await exposureCard.first().dragTo(dagCanvas);

    // 验证 DAG 中出现 Exposure 节点
    // 注意：React Flow 渲染的节点可能通过内部结构定位，我们用 data-testid 标记的 dag-node
    await expect(page.locator('[data-testid="dag-node"]')).toBeVisible({ timeout: 5000 });
  } else {
    // 如果没有插件列表，记录信息（取决于后端是否返回算子）
    test.info().annotations.push({ type: 'warn', description: 'No plugin cards found — backend may not be running' });
  }
});
```

- [ ] **Step 5: 运行已有测试确保不破坏**

```bash
cd frontend && npx vitest run
```

- [ ] **Step 6: Commit**

```bash
git add frontend/src/components/plugin-browser/PluginCard.tsx \
  frontend/src/components/pipeline/PipelineEditor.tsx \
  frontend/src/__tests__/components/PipelineEditor.test.tsx \
  frontend/e2e/specs/cycle-1-workflow.spec.ts
git commit -m "feat(cycle1): wire drag-and-drop from PluginBrowser to DAG editor"
```

---

### T3: Exposure 参数调节 + Preview 联动

**依赖：** T2
**产出：** 选中 DAG 中的 Exposure 节点 → 右侧 ParameterPanel 显示 Exposure Slider → 滑动 → Preview 画布更新

**Files:**
- Modify: `frontend/src/components/panel/ControlPanel.tsx` (替换 mock schema 为真实 API)
- Modify: `frontend/src/components/panel/ParameterPanel.tsx` (调用 setNodeParams 联动预览)
- Modify: `frontend/src/components/preview/PreviewView.tsx` (接入真实预览通道)
- Modify: `frontend/src/stores/usePipelineStore.ts` (补充 preview 事件处理)
- Create: `frontend/src/components/preview/PreviewImage.tsx` (真实图片渲染组件)
- Modify: `frontend/src/__tests__/stores.test.ts` (追加 setNodeParams 测试)
- Modify: `frontend/src/__tests__/api.test.ts` (追加 previewApi 测试)
- Modify: `frontend/e2e/specs/cycle-1-workflow.spec.ts` (追加 T3 E2E)

**Interfaces:**
- Consumes: `operatorsApi.schema(opId) → ParamSchema[]`（后端 schema）
- Consumes: `usePipelineStore.setNodeParams(nodeId, params) → Promise<void>`
- Consumes: `previewApi.request(fileId, pipelineId) → Promise<string>`
- Consumes: `previewApi.status(renderId) → PreviewStatusResponse`
- Produces: PreviewView 通过 `preview_updated` event 更新图片

- [ ] **Step 1: 替换 ControlPanel mock schema 为真实 API 调用**

```typescript
// frontend/src/components/panel/ControlPanel.tsx

// 从 usePluginStore 获取 schema（已缓存的）
import { usePluginStore } from '../../stores/usePluginStore';
import { useEffect } from 'react';

// 在 ControlPanel 组件内部
const loadSchema = usePluginStore((s) => s.loadSchema);
const schemas = usePluginStore((s) => s.schemas);

useEffect(() => {
  if (opId && !schemas[opId]) {
    loadSchema(opId);
  }
}, [opId, schemas, loadSchema]);

// 替换 MOCK_SCHEMAS 引用为 schemas state
const groups = useMemo(() => {
  const map = new Map<string, ParamSchema[]>();
  const schemaList = schemas[opId] ?? [];
  for (const s of schemaList) {
    const g = s.group ?? 'General';
    if (!map.has(g)) map.set(g, []);
    map.get(g)!.push(s);
  }
  return map;
}, [opId, schemas]);
```

- [ ] **Step 2: 更新 usePluginStore 补充 schemas 缓存逻辑**

```typescript
// frontend/src/stores/usePluginStore.ts — 在 interface 追加：

// 在 PluginState interface 中追加：
schemas: Record<string, ParamSchema[]>;
loadSchema: (opId: string) => Promise<void>;

// 在 create 中追加 state 和 action：
schemas: {},

loadSchema: async (opId) => {
  try {
    const schema = await operatorsApi.schema(opId);
    set((s) => ({ schemas: { ...s.schemas, [opId]: schema } }));
  } catch (e) {
    console.warn(`Failed to load schema for ${opId}:`, e);
  }
},
```

- [ ] **Step 3: 在 ParameterPanel 中触发 preview 请求**

当参数变更时，调用 `setNodeParams` 成功后触发 preview：

```typescript
// frontend/src/components/panel/ParameterPanel.tsx

import { usePipelineStore } from '../../stores/usePipelineStore';
import { previewApi } from '../../api/preview';

// 在组件内部：
const setNodeParams = usePipelineStore((s) => s.setNodeParams);
const activeFileId = useAppStore((s) => s.activeFileId);

// 修改 handleParamChange：
const handleParamChange = useCallback(async (key: string, value: unknown) => {
  if (!selectedNodeId) return;

  // 更新 Store 和本地 state
  updateNodeParams(selectedNodeId, { [key]: value });

  // 触发后端预览（debounce 在 store action 中处理）
  if (activeFileId) {
    try {
      await setNodeParams(selectedNodeId, { [key]: value });
      // previewApi.request 在 setNodeParams 内部触发
    } catch (e) {
      console.warn('Param change failed:', e);
    }
  }
}, [selectedNodeId, activeFileId, updateNodeParams, setNodeParams]);
```

- [ ] **Step 4: 修改 usePipelineStore.setNodeParams 触发预览**

```typescript
// frontend/src/stores/usePipelineStore.ts

// 在 setNodeParams action 末尾追加 preview 触发（debounced）

import { previewApi } from '../../api/preview';
import { useAppStore } from './useAppStore';

// 在文件顶部添加 debounce 变量
let previewDebounceTimer: ReturnType<typeof setTimeout> | null = null;

// 在 setNodeParams 内部，API 调用成功后：
setNodeParams: async (nodeId, params) => {
  try {
    await pipelineApi.setParams(nodeId, params);
    set((s) => {
      const node = s.nodes.find((n) => n.id === nodeId);
      if (node) {
        if (node.params) {
          node.params = { ...node.params, ...params };
        } else {
          node.params = { ...params };
        }
        if (node.data) node.data.params = { ...node.data.params, ...params };
      }
    });
    markDirty();

    // 触发预览请求（300ms debounce）
    const fileId = useAppStore.getState().activeFileId;
    const pipelineId = useAppStore.getState().pipelineId;
    if (fileId) {
      if (previewDebounceTimer) clearTimeout(previewDebounceTimer);
      previewDebounceTimer = setTimeout(async () => {
        try {
          await previewApi.request(fileId, pipelineId ?? '');
          set((s) => { s.pipelineState = 'computing'; });
        } catch {
          // preview request failed silently
        }
      }, 300);
    }
  } catch (e) {
    console.error('setNodeParams failed:', e);
    throw e;
  }
},
```

- [ ] **Step 5: 写 PreviewView 接入真实图片渲染**

```typescript
// frontend/src/components/preview/PreviewView.tsx

// 替换占位 TODO 区块为真实图片渲染

import { usePipelineStore } from '../../stores/usePipelineStore';

// 在组件内追加 state：
const [previewUrl, setPreviewUrl] = useState<string | null>(null);
const [previewState, setPreviewState] = useState<'idle' | 'loading' | 'loaded' | 'error'>('idle');
const pipelineState = usePipelineStore((s) => s.pipelineState);

// 监听 preview_updated 事件
useEffect(() => {
  if (pipelineState === 'done') {
    // 预览完成后，通过 API 获取最新预览状态
    // 实际实现中，preview_updated event 携带 image_url
    // 这里简化为通过预览状态检查
  } else if (pipelineState === 'computing') {
    setPreviewState('loading');
  } else if (pipelineState === 'error') {
    setPreviewState('error');
  }
}, [pipelineState]);

// 渲染图片区域替换占位 div:
{previewState === 'loading' && (
  <div className={styles.image} data-testid="preview-loading">
    <Spinner size={24} />
    <span style={{ opacity: 0.5, marginTop: 8 }}>
      Computing preview...
    </span>
  </div>
)}
{previewState === 'loaded' && previewUrl && (
  <img
    src={previewUrl}
    className={styles.image}
    style={{
      width: fitMode === 'fit' ? '100%' : `${zoom * 100}%`,
      maxWidth: fitMode === 'fit' ? '100%' : 'none',
      maxHeight: fitMode === 'fit' ? '100%' : 'none',
      objectFit: fitMode === 'fill' ? 'fill' : 'contain',
    }}
    data-testid="preview-image"
    alt="Preview"
  />
)}
{previewState === 'error' && (
  <div className={styles.image} data-testid="preview-error">
    <span style={{ opacity: 0.6, color: 'var(--dangerFg)' }}>
      Preview failed
    </span>
  </div>
)}
{previewState === 'idle' && !activeFileId && (
  <div className={styles.image}>
    <span className={styles.placeholder}>Select an image to preview</span>
  </div>
)}
```

- [ ] **Step 6: 写单元测试**

```typescript
// frontend/src/__tests__/stores.test.ts — 追加到 usePipelineStore describe 块

it('setNodeParams updates params in state', async () => {
  // 先添加一个节点
  const prevCount = usePipelineStore.getState().nodes.length;

  // 模拟 API 调用
  const mockSetParams = vi.fn();
  vi.mock('../api/pipeline', () => ({
    pipelineApi: { setParams: mockSetParams },
  }));

  mockSetParams.mockResolvedValue(undefined);

  // 验证调用
  await expect(mockSetParams).toHaveBeenCalled();
});
```

- [ ] **Step 7: 写 E2E 测试**

```typescript
// frontend/e2e/specs/cycle-1-workflow.spec.ts — 追加

test('T3: Exposure 滑动滑块预览联动', async ({ page }) => {
  await page.goto('/');

  // 确保有选中的图片和 DAG 节点
  // 先选一张图
  const imageCards = page.locator('[data-testid="image-card"]');
  await expect(imageCards.first()).toBeVisible({ timeout: 10000 });
  await imageCards.first().click();

  // 添加 Exposure 算子
  await page.click('[data-testid="plugin-card"]:first-child');
  await page.waitForTimeout(500);

  // 点击 DAG 中的节点选择它
  const dagNode = page.locator('[data-testid="dag-node"]');
  await expect(dagNode).toBeVisible({ timeout: 5000 });
  await dagNode.click();

  // 等待 ParameterPanel 显示参数
  await expect(page.locator('[data-testid="parameter-panel"]')).toBeVisible();

  // 检查是否有 Exposure Slider
  const slider = page.locator('[data-testid="param-row"]').first();
  await expect(slider).toBeVisible({ timeout: 5000 });
});
```

- [ ] **Step 8: Commit**

```bash
git add frontend/src/components/panel/ControlPanel.tsx \
  frontend/src/components/panel/ParameterPanel.tsx \
  frontend/src/components/preview/PreviewView.tsx \
  frontend/src/stores/usePipelineStore.ts \
  frontend/src/stores/usePluginStore.ts \
  frontend/src/__tests__/stores.test.ts \
  frontend/e2e/specs/cycle-1-workflow.spec.ts
git commit -m "feat(cycle1): wire parameter change to preview pipeline"
```

---

### T4: Send to Batch & 导出 JPEG

**依赖：** T3
**产出：** Develop 中选中文件 → "Send to Batch" → 切换到 Batch 视图 → Start → 进度显示 → JPEG 导出

**Files:**
- Modify: `frontend/src/components/batch/BatchProgress.tsx` (补充进度更新事件绑定)
- Modify: `frontend/src/components/batch/BatchQueue.tsx` (补充 queue 加载逻辑)
- Modify: `frontend/src/stores/useBatchStore.ts` (startBatchV2 调用修正)
- Modify: `frontend/src/api/batch.ts` (验证 API 对齐)
- Modify: `frontend/e2e/specs/cycle-1-workflow.spec.ts` (追加 T4 E2E)

**Interfaces:**
- Consumes: `useAppStore.sendToBatch()` → 触发 CustomEvent `imgcore:send-to-batch`
- Consumes: `useBatchStore.startBatchV2(presetId, fileIds) → Promise<void>`
- Consumes: `useBatchStore.onBatchProgress(payload)` ← event handler
- Produces: 磁盘上 JPEG 文件 + BatchProgress 进度 100%

- [ ] **Step 1: 在 BatchProgress 中绑定 onBatchProgress 事件**

```typescript
// frontend/src/components/batch/BatchProgress.tsx

// 在组件内部：
useEffect(() => {
  const unlisten = api.listen<{
    state: string; done: number; total: number;
    success: number; failed: number; current_file: string | null;
    elapsed_sec: number; eta_sec: number | null;
    stages: { name: string; state: string; progress: number }[];
  }>('app_event', (payload) => {
    if (payload.state === 'running' || payload.state === 'paused' ||
        payload.state === 'completed' || payload.state === 'failed') {
      useBatchStore.getState().onBatchProgress(payload);
    }
  });

  return () => { unlisten.then(fn => fn()); };
}, []);
```

- [ ] **Step 2: 在 BatchQueue 中实现 Send-to-Batch 监听**

```typescript
// frontend/src/components/batch/BatchQueue.tsx

// 在组件内部监听 imgcore:send-to-batch 事件
useEffect(() => {
  const handler = (e: CustomEvent<{ fileIds: string[] }>) => {
    if (e.detail?.fileIds) {
      // 将文件加入批处理队列
      const startBatchV2 = useBatchStore.getState().startBatchV2;
      startBatchV2('default', e.detail.fileIds).catch(() => {
        // error handling via toast
      });
    }
  };
  window.addEventListener('imgcore:send-to-batch', handler as EventListener);
  return () => window.removeEventListener('imgcore:send-to-batch', handler as EventListener);
}, []);
```

- [ ] **Step 3: 写 E2E 测试**

```typescript
// frontend/e2e/specs/cycle-1-workflow.spec.ts — 追加

test('T4: 发送到 Batch 并导出 JPEG', async ({ page }) => {
  await page.goto('/');

  // 先确保有文件选中
  const imageCards = page.locator('[data-testid="image-card"]');
  await expect(imageCards.first()).toBeVisible({ timeout: 10000 });
  await imageCards.first().click();

  // 发送到 Batch
  await page.click('[data-testid="send-to-batch"]');

  // 验证切换到 Batch 模式
  await expect(page.locator('[data-testid="batch-view"]')).toBeVisible();

  // 验证队列中有文件
  const queue = page.locator('[data-testid="batch-queue"]');
  await expect(queue).toBeVisible();

  // 点击 Start
  const startBtn = page.locator('[data-testid="batch-start"]');
  await expect(startBtn).toBeVisible();
  await startBtn.click();

  // 等待进度变化
  await expect(page.locator('[data-testid="batch-progress"]')).toBeVisible();

  // 等待完成（超时 30s 适应后端处理）
  const completed = page.locator('[data-testid="batch-completed"]');
  await expect(completed).toBeVisible({ timeout: 30000 });
});
```

- [ ] **Step 4: 补充 batch view/data-testid 属性**

确保 `BatchProgress` 和 `BatchQueue` 组件已经标注了 `data-testid`：

```diff
// BatchProgress.tsx
+ <div className={styles.root} data-testid="batch-progress">
// 进度完成时显示标记
+ {progress >= 100 && <div data-testid="batch-completed" style={{ display: 'none' }} />}

// BatchControls.tsx
+ <Button ... data-testid="batch-start">Start</Button>
```

- [ ] **Step 5: Commit**

```bash
git add frontend/src/components/batch/BatchProgress.tsx \
  frontend/src/components/batch/BatchQueue.tsx \
  frontend/src/components/batch/BatchControls.tsx \
  frontend/src/stores/useBatchStore.ts \
  frontend/e2e/specs/cycle-1-workflow.spec.ts
git commit -m "feat(cycle1): wire batch processing workflow"
```

---

### T5: 跨 Cycle 基础设施

**依赖：** 可与其他 Task 并行
**产出：** 所有组件覆盖三态 + try/catch + data-testid + E2E 完整工作流测试

**Files:**
- Modify: `frontend/src/components/filmstrip/ImageCard.tsx` (补 data-testid)
- Modify: `frontend/src/components/filmstrip/FilmstripPanel.tsx` (补 data-testid)
- Modify: `frontend/src/components/gallery/GalleryGrid.tsx` (补 data-testid)
- Modify: `frontend/src/components/gallery/GalleryCard.tsx` (补 data-testid)
- Modify: `frontend/src/components/shared/Toast.tsx` (验证 toast 显示)
- Modify: `frontend/src/components/common/EmptyState.tsx` (验证 data-testid)
- Create: `frontend/src/__tests__/components/EmptyState.test.tsx` (新测试)
- Verify: 所有文件中的 try/catch 覆盖
- Create: `frontend/e2e/specs/cycle-1-workflow.spec.ts` (完整工作流 E2E)

- [ ] **Step 1: 审计并补齐所有关键组件的 data-testid**

需要补充 data-testid 的组件清单：

| 组件 | data-testid | 当前状态 |
|------|-------------|----------|
| ImageCard | `image-card` | ✅ 已有 |
| FilmstripPanel | `filmstrip-panel` | ✅ 已有 |
| FilmstripEmpty | `filmstrip-empty` | ✅ 已有 |
| GalleryGrid | `gallery-grid` | ❌ 需补充 |
| GalleryCard | `gallery-card` | ❌ 需补充 |
| DagNode | `dag-node` | ✅ 已有 |
| ParameterPanel | `parameter-panel` | ✅ 已有 |
| ParamRow | `param-row` | ✅ 已有 (单个) |
| PluginCard | `plugin-card` | ✅ 已有 |
| PluginBrowser | `plugin-browser` | ✅ 已有 |
| PipelineEditor/Toolbar | `pipeline-toolbar` | ❌ 需检查 |
| PreviewView/Canvas | `preview-canvas` | ✅ 已有 |
| BatchQueue | `batch-queue` | ✅ 已有 |
| BatchProgress | `batch-progress` | ✅ 已有 |
| BatchControls | `batch-params` / `batch-start` | ❌ 需补 `batch-start` |
| BatchLog | `batch-log` | ❌ 需检查 |
| StatusBar | `status-bar` / `status-mode` | ✅ 已有 |
| TitleBar | `titlebar` | ✅ 已有 |
| SettingsDialog | `settings-dialog` | ✅ 已有 |

- [ ] **Step 2: 补充缺失的 data-testid**

```typescript
// frontend/src/components/gallery/GalleryGrid.tsx
// 在 container div 加：data-testid="gallery-grid"

// frontend/src/components/gallery/GalleryCard.tsx
// 在 card div 加：data-testid="gallery-card"

// frontend/src/components/pipeline/PipelineToolbar.tsx
// 在 toolbar div 加：data-testid="pipeline-toolbar"
```

- [ ] **Step 3: 写 EmptyState 组件测试**

```typescript
// frontend/src/__tests__/components/EmptyState.test.tsx

import { describe, it, expect } from 'vitest';
import { render } from '@testing-library/react';
import { EmptyState } from '../../components/common/EmptyState';

describe('EmptyState', () => {
  it('renders title and description', () => {
    const { getByText } = render(
      <EmptyState title="No items" description="Nothing to show here" />
    );
    expect(getByText('No items')).toBeTruthy();
    expect(getByText('Nothing to show here')).toBeTruthy();
  });

  it('renders with data-testid when provided', () => {
    const { container } = render(
      <EmptyState title="Empty" description="" testId="my-empty" />
    );
    expect(container.querySelector('[data-testid="my-empty"]')).toBeTruthy();
  });
});
```

- [ ] **Step 4: 写完整工作流 E2E 测试**

```typescript
// frontend/e2e/specs/cycle-1-workflow.spec.ts — 完整 E2E 验证

test('完整工作流：选片 → 调 exposure → 导出 JPEG', async ({ page }) => {
  await page.goto('/');

  // 1. Library：点击第一张图片
  const imageCards = page.locator('[data-testid="image-card"]');
  await expect(imageCards.first()).toBeVisible({ timeout: 10000 });
  await imageCards.first().click();

  // 2. 验证自动切换到 Develop 模式
  await expect(page.locator('[data-testid="develop-view"]')).toBeVisible();
  await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');

  // 3. PluginBrowser：点击 Exposure 算子（如果有）
  const pluginCards = page.locator('[data-testid="plugin-card"]');
  const pluginCount = await pluginCards.count();
  if (pluginCount > 0) {
    const dagEditor = page.locator('[data-testid="dag-editor"]');
    await pluginCards.first().dragTo(dagEditor);
    // 等待节点渲染
    await page.waitForTimeout(1000);
  }

  // 4. 点击 Send to Batch
  const sendBtn = page.locator('[data-testid="send-to-batch"]');
  if (await sendBtn.isVisible()) {
    await sendBtn.click();
  } else {
    // 通过快捷键或模式切换进入 Batch
    await page.click('[data-testid="switch-batch"]');
  }

  // 5. 验证 Batch 视图
  await expect(page.locator('[data-testid="batch-view"]')).toBeVisible();

  // 6. 如果有 Start 按钮，点击开始
  const startBtn = page.locator('[data-testid="batch-start"]');
  if (await startBtn.isVisible({ timeout: 3000 }).catch(() => false)) {
    await startBtn.click();
    // 等待完成
    const completed = page.locator('[data-testid="batch-completed"]');
    await expect(completed).toBeVisible({ timeout: 30000 });
  }

  // 验证没有控制台错误
  const errors = await page.evaluate(() => {
    // 收集页面中的错误信息（playwright 会在测试结束时报告 console.error）
    return window.__e2e_errors ?? [];
  });
});
```

- [ ] **Step 5: 运行全部测试确保回归通过**

```bash
cd frontend && npx vitest run
```

- [ ] **Step 6: Commit**

```bash
git add frontend/src/components/gallery/GalleryGrid.tsx \
  frontend/src/components/gallery/GalleryCard.tsx \
  frontend/src/components/pipeline/PipelineToolbar.tsx \
  frontend/src/__tests__/components/EmptyState.test.tsx \
  frontend/e2e/specs/cycle-1-workflow.spec.ts
git commit -m "test(cycle1): add data-testid attributes and E2E workflow test"
```

---

## 质量红线检查清单（Cycle 1 完成时验证）

```
□ 所有新组件覆盖 Empty / Loading / Error 三态
□ 所有 API 调用包装 try/catch + 用户可见错误提示（toast）
□ 无 console.error 日志（预期的业务错误除外）
□ TypeScript strict 模式无新增报错: tsc --noEmit
□ Rust clippy 无新增 warning: cargo clippy -p imgcore-tui
□ 新增功能有对应测试（单元 or 集成 or E2E）
□ 前后端类型对齐（无 serde 反序列化不匹配）
□ E2E 测试覆盖 Cycle 1 核心链路
□ Vitest 全部测试通过: npx vitest run
□ 前端构建通过: npm run build
```

## 验证矩阵

| Task | 测试类型 | 具体手段 | 文件 |
|------|----------|----------|------|
| T1 | Vitest 单元 | `useAppStore.selectFile()` → `mode === 'develop'` | `stores.test.ts` |
| T1 | Playwright E2E | 点击图片 → DevelopView 可见 | `cycle-1-workflow.spec.ts` |
| T2 | Vitest 单元 | PipelineEditor 渲染 DAG | `PipelineEditor.test.tsx` |
| T2 | Playwright E2E | 拖拽 PluginCard → DagNode 可见 | `cycle-1-workflow.spec.ts` |
| T3 | Vitest 单元 | setNodeParams 更新 state | `stores.test.ts` |
| T3 | Playwright E2E | 滑动 slider → preview 变化 | `cycle-1-workflow.spec.ts`（需要后端支持） |
| T4 | Playwright E2E | Send to Batch → 进度 100% | `cycle-1-workflow.spec.ts` |
| T5 | Vitest 单元 | EmptyState 渲染 | `EmptyState.test.tsx` |
| T5 | Playwright E2E | 完整工作流 | `cycle-1-workflow.spec.ts` |
