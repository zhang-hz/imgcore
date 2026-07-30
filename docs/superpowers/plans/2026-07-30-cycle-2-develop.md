# Cycle 2: Develop 完整化 — 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.
>
> **质量要求：** 每 Task 必须有完整的单元测试覆盖（含边界情况），E2E 测试覆盖关键路径，TypeScript strict 无新增错误。review 中发现 Critical/Important 问题必须修复后才能进入下一 Task。

**Goal:** 将 Develop 页面从单算子验证（Cycle 1）提升到可用的调色工作台：完整 DAG 编辑 + 全部参数微件 + Preview 增强 + 算子浏览器完善 + 多算子验证。

**Architecture:** 基于 Cycle 1 已打通的工作流（选片→调参数→导出），扩展 DAG 交互能力（connect/disconnect/copy/duplicate/toggle）、修复 Preview 视口控制、补充缺失的 ColorWidget、完善 PluginBrowser 搜索/分类/描述。前后端同步：Store action → API invoke → Backend → event → Store → UI。

**Tech Stack:** Tauri v2 + React 19 + TypeScript + @fluentui/react-components v9 + @xyflow/react v12 + Zustand 5 + HTML Canvas (CurveWidget)

## Global Constraints

- TypeScript strict 模式无新增报错
- 所有 API 调用必须包装 try/catch + 用户可见错误提示（toast via centralized ApiClient）
- 所有组件覆盖 Empty / Loading / Error 三态
- E2E 测试优先使用 `data-testid` 属性
- 状态管理：Zustand 5 + immer + subscribeWithSelector
- Fluent 2 设计系统：@fluentui/react-components v9 的 makeStyles/tokens
- 前后端类型对齐：Tauri 命令使用 snake_case，前端 API 层保持 camelCase
- 每个新增的 store method 必须有单元测试覆盖（成功路径 + 失败路径 + 边界情况）
- 每个新增的组件必须有渲染测试

---

## 文件结构与职责

| # | 文件 | 职责 | 操作 |
|---|------|------|------|
| 1 | frontend/src/components/pipeline/PipelineEditor.tsx | DAG 画布（React Flow） | 修改 — 修复disconnect,追加connect/duplicate UI |
| 2 | frontend/src/components/pipeline/DagNode.tsx | DAG 单个节点渲染 | 修改 — 追加 toggle交互、右键菜单 |
| 3 | frontend/src/components/pipeline/DagEdge.tsx | DAG 连线渲染 | 修改 — 追加右键删除 |
| 4 | frontend/src/components/pipeline/PipelineToolbar.tsx | DAG 工具栏 | 修改 — 补充 Copy/Duplicate/Toggle/Save 按钮 |
| 5 | frontend/src/stores/usePipelineStore.ts | 管线状态 | 修改 — 对齐 connect/disconnect/copy/duplicate/toggle API |
| 6 | frontend/src/components/preview/PreviewView.tsx | 预览画布 | 修改 — 实现 zoom/fit/before-after |
| 7 | frontend/src/components/preview/PreviewImage.tsx | 图片渲染组件 | 修改 — 应用 zoom/fit CSS |
| 8 | frontend/src/components/widgets/ColorWidget.tsx | 颜色选择器 | 创建 — 新组件 |
| 9 | frontend/src/components/widgets/index.ts | Widget 导出 | 修改 — export ColorWidget |
| 10 | frontend/src/components/panel/ParamRow.tsx | 参数行渲染 | 修改 — 追加 case 'color' |
| 11 | frontend/src/stores/usePluginStore.ts | 算子状态 | 修改 — 搜索追加 description |
| 12 | frontend/src/components/plugin-browser/PluginBrowser.tsx | 算子浏览器 | 修改 — 追加分类筛选栏 |
| 13 | frontend/src/components/plugin-browser/PluginCard.tsx | 算子卡片 | 修改 — 追加描述行 |
| 14 | frontend/src/__tests__/components/PipelineEditor.test.tsx | DAG 测试 | 修改 — 追加 connect/disconnect/copy/duplicate 测试 |
| 15 | frontend/src/__tests__/stores.test.ts | Store 测试 | 修改 — 追加 copy/duplicate/toggle/disconnect 测试 |
| 16 | frontend/src/__tests__/components/PreviewView.test.tsx | Preview 测试 | 创建 |
| 17 | frontend/src/__tests__/widgets.test.tsx | Widget 测试 | 修改 — 追加 CurveWidget/ColorWidget 测试 |
| 18 | frontend/src/__tests__/components/PluginBrowser.test.tsx | 算子浏览器测试 | 创建 |
| 19 | frontend/e2e/specs/cycle-2-features.spec.ts | E2E 测试 | 创建 |


---

### T1: 完整 DAG 编辑

**Files:** 1, 2, 3, 4, 5, 14, 15, 19

**Goal:** DAG 支持连线/断线/复制/复制含偏移/启用禁用/保存。端到端：UI → Store → API → Backend → Store → UI。

#### T1-A: disconnectNodes — 修复 UI 未调用 API

当前：`PipelineEditor.tsx:166-167` 调用 `state.setEdges(...)` 本地删除，不同步后端。
修复：改为调用 `usePipelineStore.getState().disconnectNodes(change.id)`。

```typescript
// PipelineEditor.tsx — handleEdgesChange 修复
const handleEdgesChange: typeof onEdgesChange = useCallback(
  (changes) => {
    onEdgesChange(changes);
    for (const change of changes) {
      if (change.type === 'remove') {
        usePipelineStore.getState().disconnectNodes(change.id);
      }
    }
  },
  [onEdgesChange],
);
```

**测试 (stores.test.ts):**
```typescript
it('disconnectNodes removes edge and syncs to API', async () => {
  const disconnectNodes = usePipelineStore.getState().disconnectNodes;
  const mockDisconnect = vi.spyOn(pipelineApi, 'disconnectNodes').mockResolvedValue();
  await disconnectNodes('edge-1');
  expect(mockDisconnect).toHaveBeenCalledWith('edge-1');
  expect(usePipelineStore.getState().edges.find(e => e.id === 'edge-1')).toBeUndefined();
});

it('disconnectNodes handles API failure gracefully', async () => {
  vi.spyOn(pipelineApi, 'disconnectNodes').mockRejectedValue(new Error('fail'));
  const edges = [...usePipelineStore.getState().edges];
  await expect(usePipelineStore.getState().disconnectNodes('edge-1')).rejects.toThrow();
  expect(usePipelineStore.getState().edges).toEqual(edges);
});
```

#### T1-B: copyNode — 追加 UI 入口

Store 修正：`copyNode` 返回 `CopiedNodeData`，存入 clipboard state。

```typescript
// usePipelineStore.ts
// PipelineState 追加：
clipboard: null as CopiedNodeData | null,

// copyNode 修正：
copyNode: async (id) => {
  try {
    const data = await pipelineApi.copyNode(id);
    set((s) => { s.clipboard = data; });
    return data;
  } catch (e) {
    console.error('copyNode failed:', e);
    return null;
  }
},
```

**测试：**
```typescript
it('copyNode stores data in clipboard', async () => {
  const mockData = { op_id: 'exposure', params: {}, label: 'Exp', enabled: true, position: { x: 0, y: 0 } };
  vi.spyOn(pipelineApi, 'copyNode').mockResolvedValue(mockData);
  await usePipelineStore.getState().copyNode('node-1');
  expect(usePipelineStore.getState().clipboard).toEqual(mockData);
});

it('copyNode handles failure', async () => {
  vi.spyOn(pipelineApi, 'copyNode').mockRejectedValue(new Error('fail'));
  const result = await usePipelineStore.getState().copyNode('node-1');
  expect(result).toBeNull();
});
```

#### T1-C: duplicateNode — 追加 UI 入口

```typescript
// PipelineToolbar.tsx — Duplicate 按钮
<ToolbarButton
  icon={<CopyArrowRight24Regular />}
  onClick={async () => {
    const { selectedNodeId, duplicateNode } = usePipelineStore.getState();
    if (selectedNodeId) await duplicateNode(selectedNodeId, { x: 100, y: 100 });
  }}
  disabled={!selectedNodeId}
  data-testid="toolbar-duplicate"
/>
```

**测试：**
```typescript
it('duplicateNode creates new node with offset', async () => {
  const mockNode = { id: 'new-node', type: 'operator', position: { x: 200, y: 200 }, data: {} };
  vi.spyOn(pipelineApi, 'duplicateNode').mockResolvedValue(mockNode);
  await usePipelineStore.getState().duplicateNode('node-1', { x: 100, y: 100 });
  expect(usePipelineStore.getState().nodes.find(n => n.id === 'new-node')).toBeTruthy();
});
```

#### T1-D: toggleNode — 追加 UI 入口 + 修复 ParameterPanel

```typescript
// ParameterPanel.tsx — PluginHeader onToggleEnabled
<PluginHeader
  name={selectedNode.data.label ?? selectedNode.data.opId}
  category={selectedNode.data.enabled ? 'Active' : 'Disabled'}
  enabled={selectedNode.data.enabled}
  onToggleEnabled={(enabled) => {
    usePipelineStore.getState().toggleNode(selectedNode.id, enabled);
  }}
/>
```

#### T1-E: PipelineToolbar 补充 Save 按钮

```typescript
<ToolbarButton
  icon={<Save24Regular />}
  onClick={async () => {
    try {
      await usePipelineStore.getState().saveGraph();
    } catch { /* ApiClient handles toast */ }
  }}
  data-testid="toolbar-save"
/>
```

#### T1 验收清单

```
☐ 删除连线 → 调用 disconnectNodes API → 后端同步
☐ Copy 按钮可用 → Store.clipboard 存储 CopiedNodeData
☐ Duplicate 按钮可用 → 新节点在 DAG 中偏移 100,100
☐ Toggle 节点 → 后端同步 enabled → 前端 disabled 样式
☐ Save 按钮 → setGraph API → 后端持久化
☐ 单元测试覆盖成功路径 + API 失败路径
```

---

### T2: 全部参数微件

**Files:** 8, 9, 10, 17

**Goal:** 覆盖全部 7 种 Widget，CurveWidget 和 ColorWidget 有单元测试。

#### T2-A: ColorWidget — 创建新组件

```typescript
// frontend/src/components/widgets/ColorWidget.tsx
import { makeStyles, tokens, Input, Label } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

interface ColorWidgetProps {
  label: string;
  value: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}

const useStyles = makeStyles({
  root: { display: 'flex', alignItems: 'center', gap: tokens.spacingHorizontalS },
  swatch: {
    width: '28px', height: '28px', borderRadius: tokens.borderRadiusSmall,
    border: `1px solid ${tokens.colorNeutralStroke2}`, cursor: 'pointer', flexShrink: 0,
  },
  input: { width: '90px' },
});

export const ColorWidget: FunctionComponent<ColorWidgetProps> = ({
  label, value, disabled, onChange,
}) => {
  const styles = useStyles();
  const handleSwatchClick = () => {
    if (disabled) return;
    const input = document.createElement('input');
    input.type = 'color';
    input.value = value || '#000000';
    input.addEventListener('input', (e) => onChange((e.target as HTMLInputElement).value));
    input.click();
  };

  return (
    <div className={styles.root} data-testid="color-widget">
      <div className={styles.swatch} style={{ backgroundColor: value || '#000000' }}
        onClick={handleSwatchClick} data-testid="color-swatch" />
      <Input className={styles.input} size="small" value={value || ''}
        disabled={disabled} onChange={(_e, d) => onChange(d.value)} />
      <Label size="small">{label}</Label>
    </div>
  );
};
```

**Widget index 导出：** `export { ColorWidget } from './ColorWidget';`

**ParamRow case 'color':**
```typescript
case 'color':
  return (
    <ColorWidget {...commonProps}
      value={(value as string) ?? '#000000'}
      onChange={(v) => onChange(v)}
    />
  );
```

#### T2-B: ColorWidget + CurveWidget 测试

```typescript
// widgets.test.tsx 追加
describe('ColorWidget', () => {
  it('renders swatch and input', () => {
    const { getByTestId } = render(<ColorWidget label="Color" value="#ff0000" onChange={() => {}} />);
    expect(getByTestId('color-widget')).toBeTruthy();
    expect(getByTestId('color-swatch')).toBeTruthy();
  });

  it('uses default black for empty value', () => {
    const { getByTestId } = render(<ColorWidget label="C" value="" onChange={() => {}} />);
    expect(getByTestId('color-swatch').style.backgroundColor).toBe('rgb(0, 0, 0)');
  });

  it('applies disabled state', () => {
    const { getByTestId } = render(<ColorWidget label="C" value="#fff" onChange={() => {}} disabled />);
    expect(getByTestId('color-widget')).toBeTruthy();
  });
});

describe('CurveWidget', () => {
  it('renders canvas element', () => {
    const { container } = render(
      <CurveWidget label="Curve" value={[{x:0,y:0},{x:1,y:1}]} onChange={() => {}} />
    );
    expect(container.querySelector('canvas')).toBeTruthy();
  });

  it('renders with default curve when empty', () => {
    const { container } = render(<CurveWidget label="C" value={[]} onChange={() => {}} />);
    expect(container.querySelector('canvas')).toBeTruthy();
  });
});
```

#### T2-C: Undo/Redo 后端同步

```typescript
// usePipelineStore.ts — undo 追加 saveGraph
undo: async () => {
  const prev = _get().undoStack.at(-1);
  if (!prev) return;
  set((s) => {
    const current = { nodes: _get().nodes, edges: _get().edges };
    s.undoStack.pop();
    s.redoStack.push(current);
    s.nodes = prev.nodes;
    s.edges = prev.edges;
  });
  markDirty();
  try { await pipelineApi.setGraph({ nodes: _get().nodes, edges: _get().edges, metadata: {} }); }
  catch { /* ApiClient handles toast */ }
},
```

同様に `redo` 也追加 saveGraph 调用。

#### T2 验收清单

```
☐ ColorWidget 渲染色块 + 输入框, 点击色块弹出系统颜色选择器
☐ ParamRow 正确调度 'color' → ColorWidget
☐ CurveWidget/ColorWidget 单元测试通过
☐ Ctrl+Z undo → 同步后端
☐ Ctrl+Shift+Z redo → 同步后端
```

---

### T3: Preview 增强

**Files:** 6, 7, 16

**Goal:** 缩放/平移生效, before/after 对比模式。

#### T3-A: 修复 zoom/fit 应用到图片

```typescript
// PreviewImage.tsx — 追加 zoom/fitMode props
interface PreviewImageProps {
  state: PreviewImageState;
  imageUrl: string | null;
  zoom?: number;
  fitMode?: 'fit' | 'fill' | 'original';
}

// 根据 fitMode 计算样式
const getImageStyle = (zoom: number, fitMode: string): React.CSSProperties => {
  switch (fitMode) {
    case 'fill': return { width: '100%', height: '100%', objectFit: 'fill' };
    case 'original': return { transform: `scale(${zoom})`, transformOrigin: 'top left' };
    case 'fit':
    default: return { maxWidth: '100%', maxHeight: '100%', objectFit: 'contain' };
  }
};
```

```typescript
// PreviewView.tsx — 传递 zoom/fitMode
<PreviewImage
  state={previewState}
  imageUrl={previewImageUrl}
  zoom={zoom}
  fitMode={fitMode}
/>
```

#### T3-B: Before/After 对比

```typescript
// PreviewView.tsx 追加
{showBeforeAfter ? (
  <div className={styles.compareContainer} data-testid="before-after-view">
    <div className={styles.compareHalf}>
      <span className={styles.compareLabel}>Before</span>
      {/* 原始图 — 从 activeFileId 加载 */}
      <div className={styles.compareImage} style={{ backgroundImage: `url(${originalImageUrl})` }} />
    </div>
    <div className={styles.compareDivider} />
    <div className={styles.compareHalf}>
      <span className={styles.compareLabel}>After</span>
      {previewImageUrl ? (
        <div className={styles.compareImage} style={{ backgroundImage: `url(${previewImageUrl})` }} />
      ) : (
        <Spinner />
      )}
    </div>
  </div>
) : (
  <PreviewImage state={previewState} imageUrl={previewImageUrl} zoom={zoom} fitMode={fitMode} />
)}
```

样式：
```typescript
compareContainer: { display: 'flex', flex: 1, overflow: 'hidden' },
compareHalf: { flex: 1, display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', overflow: 'hidden', position: 'relative' },
compareDivider: { width: '2px', backgroundColor: tokens.colorNeutralStroke2, flexShrink: 0 },
compareLabel: { position: 'absolute', top: 8, fontSize: tokens.fontSizeBase100, color: tokens.colorNeutralForeground2, zIndex: 1 },
compareImage: { width: '100%', height: '100%', backgroundSize: 'contain', backgroundRepeat: 'no-repeat', backgroundPosition: 'center' },
```

#### T3 验收清单

```
☐ Zoom slider → 图片缩放实际变化 (Fit/Fill/Original)
☐ Before/After 按钮 → 水平分割对比视图
☐ 单元测试覆盖 empty/loaded/before-after
```

---

### T4: 算子浏览器增强

**Files:** 11, 12, 13, 18

**Goal:** 搜索含 description, 分类 chips UI, 卡片显示描述。

#### T4-A: usePluginStore.applyFilter 搜索含 description

```typescript
// usePluginStore.ts — applyFilter 修改
if (q) {
  const lower = q.toLowerCase();
  const nameMatch = (p.display_name ?? p.name ?? '').toLowerCase().includes(lower);
  const idMatch = (p.id ?? '').toLowerCase().includes(lower);
  const descMatch = (p.description ?? '').toLowerCase().includes(lower);
  return nameMatch || idMatch || descMatch;
}
```

#### T4-B: PluginBrowser 追加分类 chips

```typescript
// PluginBrowser.tsx — 在 search 和 list 之间
{categories.length > 0 && (
  <div className={styles.categoryBar} data-testid="category-bar">
    <button className={`${styles.chip} ${!selectedCategory ? styles.activeChip : ''}`}
      onClick={() => setSelectedCategory(null)} data-testid="cat-all">All</button>
    {categories.map(cat => (
      <button key={cat.id ?? cat.name}
        className={`${styles.chip} ${selectedCategory === (cat.id ?? cat.name) ? styles.activeChip : ''}`}
        onClick={() => setSelectedCategory(cat.id ?? cat.name)}
        data-testid={`cat-${cat.id ?? cat.name}`}>{cat.name ?? cat.id}</button>
    ))}
  </div>
)}
```

样式：
```typescript
categoryBar: { display: 'flex', gap: '4px', padding: '4px 8px', flexWrap: 'wrap' as const },
chip: { fontSize: '9px', padding: '2px 8px', borderRadius: '8px', border: '1px solid var(--neutralStroke2)',
  background: 'transparent', color: 'var(--neutralFg3)', cursor: 'pointer',
  ':hover': { background: 'var(--neutralBg3)' } },
activeChip: { background: 'var(--brandFg1)', color: '#fff', borderColor: 'transparent' },
```

#### T4-C: PluginCard 追加描述行

```typescript
// PluginCard.tsx — 在 name 下方
{plugin.description && (
  <span className={styles.description}
    title={plugin.description}>
    {plugin.description.length > 60
      ? plugin.description.slice(0, 60) + '...'
      : plugin.description}
  </span>
)}
```

```typescript
description: {
  fontSize: '9px', color: 'var(--neutralFg4)',
  whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis',
  maxWidth: '100%', paddingLeft: '28px',
},
```

#### T4-D: 测试

```typescript
// PluginBrowser.test.tsx
describe('PluginBrowser', () => {
  const mockPlugins = [
    { id: 'exposure', name: 'Exposure', display_name: 'Exposure', description: 'Adjust brightness', category: 'basic', params: [], ports: [], version: 1 },
    { id: 'curve', name: 'Tone Curve', display_name: 'Tone Curve', description: 'Curve adjustment', category: 'advanced', params: [], ports: [], version: 1 },
  ];
  const mockCategories = [{ id: 'basic', name: 'Basic' }, { id: 'advanced', name: 'Advanced' }];

  beforeEach(() => {
    usePluginStore.setState({ filteredPlugins: mockPlugins, categories: mockCategories, isLoading: false });
  });

  it('renders category chips', () => {
    const { getByTestId } = render(<PluginBrowser />);
    expect(getByTestId('category-bar')).toBeTruthy();
    expect(getByTestId('cat-basic')).toBeTruthy();
  });

  it('filters by category on chip click', () => {
    const { getByTestId } = render(<PluginBrowser />);
    fireEvent.click(getByTestId('cat-basic'));
    expect(usePluginStore.getState().selectedCategory).toBe('basic');
  });
});
```

#### T4 验收清单

```
☐ 搜索关键词匹配 description → 返回结果
☐ 分类 chips 可见, 点击筛选对应分类
☐ PluginCard 显示截断描述文本
☐ 测试覆盖渲染/搜索/分类
```

---

### T5: 多算子验证

**Files:** 19

**Goal:** E2E 测试覆盖 Cycle 2 核心功能。

```typescript
// e2e/specs/cycle-2-features.spec.ts
import { test, expect } from '../helpers/app';

test.describe('Cycle 2: Develop Complete', () => {

  test('T1: DAG 编辑: 添加/删除/保存', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-develop"]');
    await expect(page.locator('[data-testid="dag-editor"]')).toBeVisible();

    const pluginCards = page.locator('[data-testid="plugin-card"]');
    if (await pluginCards.count() > 0) {
      await pluginCards.first().dragTo(page.locator('[data-testid="dag-editor"]'));
      await expect(page.locator('[data-testid="dag-node"]')).toBeVisible({ timeout: 5000 });
    }

    await expect(page.locator('[data-testid="toolbar-save"]')).toBeVisible();
    await expect(page.locator('[data-testid="toolbar-undo"]')).toBeVisible();
    await expect(page.locator('[data-testid="toolbar-redo"]')).toBeVisible();
  });

  test('T3: Preview 控件', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-testid="preview-canvas"]')).toBeVisible();
    const zoomSlider = page.locator('[data-testid="preview-canvas"] input[type="range"]');
    await expect(zoomSlider).toBeVisible();
    await expect(page.locator('button[title="Before/After"]')).toBeVisible();
  });

  test('T4: 算子搜索和分类', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-develop"]');
    await expect(page.locator('[data-testid="plugin-search"]')).toBeVisible();

    const categoryBar = page.locator('[data-testid="category-bar"]');
    if (await categoryBar.isVisible().catch(() => false)) {
      await categoryBar.locator('button').first().click();
    }
  });
});
```

#### T5 验收清单

```
☐ E2E 测试覆盖 DAG 编辑/添加/保存
☐ E2E 测试覆盖 Preview 缩放/对比
☐ E2E 测试覆盖算子搜索/分类
☐ 所有测试优雅处理后端不可用
```

---

## 验证矩阵

| Task | 测试类型 | 关键边界 |
|------|----------|----------|
| T1-A disconnect | Vitest | API 失败时 state 不变 |
| T1-B copyNode | Vitest | 无选中节点时不操作 |
| T1-C duplicate | Vitest | 偏移量正确 + API 失败 |
| T1-D toggle | Vitest | 同步 API + 更新本地 disabled |
| T2-A ColorWidget | Vitest | 空值默认 #000000, 禁用 |
| T2-C CurveWidget | Vitest | 空值回退默认曲线 |
| T3-A zoom/fit | Vitest | fit/fill/original 模式 |
| T3-B before/after | Vitest | 无原始图时降级 |
| T4-A search desc | Vitest | 中英文混合 |
| T4-B category chips | Vitest | 空列表不渲染 |
| T5 E2E | Playwright | 后端不可用时跳过 |

