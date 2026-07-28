# 系统性修复 Phase 3 设计规格 — 组件 + CSS 修复

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-28
> **基于**: `docs/superpowers/reviews/03-frontend-components.md`, `docs/superpowers/reviews/07-css-design.md`, `docs/superpowers/reviews/06-error-handling.md`

---

## 1. 范围与目标

### 1.1 范围

修复 React 组件层的渲染逻辑错误、CSS 样式与设计令牌一致性、数据测试属性覆盖。

| 子模块 | 修复项数 | 涉及级别 |
|--------|---------|---------|
| 渲染逻辑缺陷 | 4 项 | Bug |
| 状态覆盖缺口 | 3 项 | 功能缺失 |
| 事件泄漏风险 | 2 项 | 内存泄漏 |
| data-testid 补全 | ~37 个组件 | 测试能力 |
| CSS 硬编码颜色 | ~80 值/11 组件 | 可维护性 |
| DAG CSS 令牌迁移 | 1 文件 | 可维护性 |
| 动画去重 | 3 组 | 可维护性 |
| 错误处理修复 | 1 项 | 可靠性 |

### 1.2 目标

- 消除 4 个渲染 Bug（B1-B4）
- 补充 3 个组件 Loading/Empty 状态
- 消除 2 个事件泄漏风险
- 37 个组件补充 data-testid
- ~80 处硬编码颜色替换为 CSS 令牌
- DAG CSS 迁移到 Fluent 2 令牌
- 消除动画定义重复
- 补充 8+ 个 Store 方法的错误处理

### 1.3 不在范围内

- 后端/API 层 → Phase 1
- Store 逻辑 → Phase 2
- 测试/CI → Phase 4
- 浅色主题 → 后续 Sprint

---

## 2. 修改清单

### 2.1 渲染逻辑修复

| # | 问题 | 文件 | 类型 |
|---|------|------|------|
| P3-1 | ResizablePanel isAnimating 永不清零 | `layout/ResizablePanel.tsx` | Bug |
| P3-2 | BatchProgress.fmtTimer s 用两次 → MM:SS:SS | `batch/BatchProgress.tsx` | Bug |
| P3-3 | DagEdge @keyframes 缺 from(0%) 状态 | `pipeline/DagEdge.tsx` | Bug |
| P3-4 | PipelineEditor sync effect 覆盖拖拽位置 | `pipeline/PipelineEditor.tsx` | Bug |
| P3-5 | GalleryCard 缺 skeleton 加载占位 | `gallery/GalleryCard.tsx` | 缺失状态 |
| P3-6 | PluginBrowser 缺 loading 态 | `plugin-browser/PluginBrowser.tsx` | 缺失状态 |
| P3-7 | PreviewView 缺加载指示器 + 硬编码 16/9 | `preview/PreviewView.tsx` | 缺失状态 |
| P3-8 | Splitter window 事件泄漏 | `layout/Splitter.tsx` | 泄漏风险 |

### 2.2 data-testid 补全

约 37 个组件（按分组）：

| 分组 | 组件 |
|------|------|
| layout | ResizablePanel, Splitter, EditLayout, BatchLayout |
| filmstrip | FilmstripToolbar, MultiSelectBar, SortBar, SidebarHeader |
| pipeline | DagEdge |
| plugin-browser | PluginBrowser, PluginCard, PluginSearch |
| panel | ContextBar, ControlPanel, ParamRow, ParamSection, PluginHeader |
| widgets | SliderWidget, NumberWidget, EnumWidget, BoolWidget, TextWidget, FilePathWidget, CurveWidget |
| batch | BatchQueueRow, BatchLog, StageProgress |
| shared | Toast, ContextMenu, Modal, Skeleton, Spinner, Badge |
| common | ErrorBoundary, OverrideDot, EmptyState, ConfirmDialog, StatusDot |
| gallery | GalleryCard |
| info | ExifView, HistogramView, RatingEditor |

### 2.3 CSS 令牌修复

| # | 组件 | 硬编码值→令牌 | 数量 |
|---|------|---------------|:----:|
| P3-9 | TitleBar | `#141414`→`--neutralBg1`, `#383838`→`--neutralStroke1`, `#479ef5`→`--brandFg1`, `#f5f5f5`→`--neutralFg1`, `#6e6e6e`→`--neutralFg3`, `#505050`→`--neutralFg4` | ~30 |
| P3-10 | StatusBar | `#141414`→`--neutralBg1`, `#383838`→`--neutralStroke1`, `#adadad`→`--neutralFg2`, `#54b054`→`--successFg`, `#d59900`→`--warningFg`, `#d13447`→`--dangerFg` | ~15 |
| P3-11 | DagNode | `#1f1f1f`→`--neutralBg2`, `#4a4a4a`→`--neutralStroke2`, `shadow`→`--shadow4` | ~10 |
| P3-12 | PipelineToolbar | `#1f1f1f`→`--neutralBg2`, `#383838`→`--neutralStroke1`, 颜色替换 | ~8 |
| P3-13 | PipelineEditor | `#141414`→`--neutralBg1` | 2 |
| P3-14 | DagEdge | `#479ef5`→`--brandFg1` | 1 |
| P3-15 | Modal | overlay/dialog bg/border/radius 全部替换 | 4 |
| P3-16 | Spinner | 边框颜色替换 | 2 |
| P3-17 | Badge | 语义颜色替换 | 5+ |
| P3-18 | Skeleton | bg/radius 替换 | 2 |
| P3-19 | PluginCard/Browser/Search | 背景/文字/边框替换 | ~15 |
| P3-20 | Batch components | `#ff453a`→`--dangerFg`, `#479ef5`→`--brandFg1` | 5+ |
| P3-21 | ImageList | `#505050`→`--neutralFg4` | 1 |
| P3-22 | DAG CSS (`dag.css`) | 旧 tokens→Fluent 2 tokens | 全文件 |
| P3-23 | CurveWidget canvas ctx | 旧 CSS 变量→Fluent 2 | canvas 代码 |

### 2.4 其他

| # | 改动 | 文件 | 类型 |
|---|------|------|------|
| P3-24 | 消除动画重复（slideIn/pulse/spin 在 tokens.css 中已定义） | 各组件 → 引用 tokens | 清理 |
| P3-25 | useFilmstripStore createGroup 添加 try/catch | `stores/useFilmstripStore.ts` | 错误处理 |
| P3-26 | usePipelineStore 13 个方法添加 try/catch | `stores/usePipelineStore.ts` | 错误处理 |
| P3-27 | useBatchStore 4 个方法添加 try/catch | `stores/useBatchStore.ts` | 错误处理 |
| P3-28 | 重复 data-testid 修复（ImageList/FilmstripEmptyState） | `filmstrip/` | 测试 |

---

## 3. 详细修复设计

### 3.1 P3-1: ResizablePanel isAnimating 永不清零

**问题**：`handleCollapseToggle` 设 `setIsAnimating(true)`，但动画结束后不重置。

**修复**：使用 `transitionend` 事件或 `useEffect` 清理：

```typescript
// 方案：在面板元素上添加 transitionend 监听
const panelRef = useRef<HTMLDivElement>(null);

useEffect(() => {
  const el = panelRef.current;
  if (!el || !isAnimating) return;
  const onEnd = () => setIsAnimating(false);
  el.addEventListener('transitionend', onEnd);
  return () => el.removeEventListener('transitionend', onEnd);
}, [isAnimating]);
```

### 3.2 P3-2: BatchProgress fmtTimer

```typescript
// 当前 — s 用两次
return `${m}:${s}:${s}`;  // → MM:SS:SS

// 修复
return `${m}:${s}`;       // → MM:SS
```

### 3.3 P3-3: DagEdge 动画 @keyframes

```css
/* 当前 — 缺 from */
@keyframes computingPath {
  to { stroke-dashoffset: -9; }
}

/* 修复 */
@keyframes computingPath {
  0% { stroke-dashoffset: 0; }
  to { stroke-dashoffset: -9; }
}
```

### 3.4 P3-4: PipelineEditor 拖拽干扰

**问题**：Store→ReactFlow 的同步 `useEffect` 在拖拽中触发（因其他操作导致 store 变化），覆盖 React Flow 的内部拖拽位置。

**修复**：增加 isDragging 标记：

```typescript
const isDraggingRef = useRef(false);

const onNodeDragStart = useCallback(() => {
  isDraggingRef.current = true;
}, []);

const onNodeDragStop = useCallback(
  (_: MouseEvent | TouchEvent, node: Node) => {
    isDraggingRef.current = false;
    moveNode(node.id, { x: node.position.x, y: node.position.y });
  },
  [moveNode],
);

// sync effect: 拖拽中不覆盖位置
useEffect(() => {
  if (isDraggingRef.current) return;
  setNodes(/* ... */);
  setEdges(/* ... */);
}, [storeNodes, storeEdges]);
```

### 3.5 P3-5/6/7: 状态覆盖缺口

**GalleryCard**：无缩略图时显示 `<Skeleton>`（参考 `ImageCard` 模式）。

**PluginBrowser**：加载中显示 `<Spinner>` 或骨架屏，加载完成后再渲染列表。

**PreviewView**：有 `activeFileId` 但无预览时显示加载指示器；长宽比从图像实际尺寸获取而非硬编码 `16/9`。

### 3.6 P3-8: Splitter 事件泄漏

```typescript
// 当前 — mousedown/mouseup 在 window 上，组件卸载不清理
// 修复 — 使用 useEffect 的 cleanup
const Splitter = ({ direction, onResize }: SplitterProps) => {
  const isDragging = useRef(false);
  
  useEffect(() => {
    const handleMouseMove = (e: MouseEvent) => { ... };
    const handleMouseUp = () => { ... };
    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };
  }, [direction, onResize]);
  
  // ...
};
```

### 3.7 P3-9~P3-23: CSS 令牌替换

以 **TitleBar**（P3-9）为示例映射：

| 硬编码值 | 令牌 | 出现次数 |
|----------|------|:--------:|
| `#141414` | `var(--neutralBg1)` | 3 |
| `#383838` | `var(--neutralStroke1)` | 2 |
| `#479ef5` | `var(--brandFg1)` | 3 |
| `#f5f5f5` | `var(--neutralFg1)` | 2 |
| `#6e6e6e` | `var(--neutralFg3)` | 3 |
| `#505050` | `var(--neutralFg4)` | 3 |
| `#292929` | `var(--neutralBg3)` | 2 |
| `#333333` | `var(--neutralBg4)` | 1 |
| `#adadad` | `var(--neutralFg2)` | 1 |
| `#54b054` | `var(--successFg)` | 1 |
| `#d59900` | `var(--warningFg)` | 1 |
| `#d13447` | `var(--dangerFg)` | 1 |

**注意**：`makeStyles` 中使用 CSS 令牌需通过 `tokens` import 或字符串引用 `var(--xxx)`。Fluent UI 的 `makeStyles` 支持两种方式。

**DAG CSS（P3-22）** 令牌映射：

| 旧变量 | 新 Fluent 2 令牌 |
|--------|-----------------|
| `var(--color-bg-primary)` | `var(--neutralBg1)` |
| `var(--color-bg-secondary)` | `var(--neutralBg2)` |
| `var(--color-accent)` | `var(--brandFg1)` |
| `var(--color-text-primary)` | `var(--neutralFg1)` |
| `var(--color-border-default)` | `var(--neutralStroke1)` |
| `var(--color-canvas-dot)` | `var(--neutralBg3)` |

### 3.8 P3-24: 动画去重

| tokens.css 定义 | 组件重定义 | 修复 |
|----------------|-----------|------|
| `@keyframes slideIn` | `Toast.tsx` | Toast 引用 `var(--xxx)`，删除组件内定义 |
| `@keyframes pulse` | `Skeleton.tsx` | 同上 |
| `@keyframes spin` | `Spinner.tsx` | 同上 |

### 3.9 P3-25~P3-27: 错误处理补全

**问题**：8+ Store 方法无 `try/catch`，API 失败时抛出未捕获异常。

**修复模式**：

```typescript
// 统一模式：每个 API 调用方法包装 try/catch + toast
async someApiAction(args) {
  try {
    const result = await api.someCall(args);
    set((s) => { s.data = result; });
  } catch (e) {
    // 错误已在 ApiClient 中触发 Toast，这里做状态回滚
    console.error('someApiAction failed:', e);
    // 必要时恢复状态
    throw e;  // 或静默失败视操作重要性而定
  }
}
```

受影响方法清单：

| Store | 方法 | 修复策略 |
|-------|------|---------|
| useFilmstripStore | createGroup, renameGroup, removeGroup, addFilesToGroup, removeFilesFromGroup, setGroupColor | 加 try/catch + 乐观更新回滚 |
| usePipelineStore | savePipelineAs, loadPipeline, addOpNode, renameNodeV2, duplicateNode, toggleNode, connectNodes, disconnectNodes, setNodeParams, getNodeParams, validate, getStatus, getLogs | 加 try/catch |
| useBatchStore | pauseBatchV2, resumeBatch, cancelBatchV2, retryItems | 加 try/catch |

### 3.10 P3-28: 重复 data-testid

**问题**：`ImageList.tsx` 和 `FilmstripEmptyState.tsx` 共用 `data-testid="filmstrip-empty"`。

**修复**：分别改为 `"image-list"` 和 `"filmstrip-empty"`（保留后者给 EmptyState，改 ImageList 的默认 ID）。

---

## 4. 验收标准

| # | 标准 | 验证方式 |
|---|------|---------|
| 1 | ResizablePanel 折叠后动画恢复正常 | 手动测试 |
| 2 | BatchProgress 格式化显示正确（MM:SS 或 HH:MM:SS） | 代码审查 |
| 3 | DagEdge 计算中动画有完整 from→to 循环 | 代码审查 |
| 4 | 拖拽 DAG 节点时不受其他 store 更新干扰 | 手动测试 |
| 5 | 无缩略图时 GalleryCard 显示骨架屏 | 手动测试 |
| 6 | PluginBrowser 加载中显示指示器 | 手动测试 |
| 7 | PreviewView 有 activeFileId 但未渲染时显示加载态 | 手动测试 |
| 8 | Splitter 卸载时正确清理事件监听 | 代码审查 |
| 9 | TitleBar/StatusBar/DagNode 等使用 CSS 令牌而非硬编码值 | grep 搜索 |
| 10 | dag.css 使用 Fluent 2 令牌 | grep 搜索 |
| 11 | 无重复 `@keyframes` 定义 | 代码审查 |
| 12 | 错误处理覆盖前 8+ 个未保护的 Store 方法 | 代码审查 |
| 13 | npx tsc --noEmit 通过 | 编译 |
| 14 | npx vitest run 通过 | 测试 |
