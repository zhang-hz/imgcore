# 系统性修复 Phase 3 实现计划 — 组件 + CSS + 错误处理

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix 4 rendering bugs, add 3 missing loading states, fix 2 event leaks, replace ~80 hardcoded colors with CSS tokens, add try/catch to ~20 store methods, add data-testid to ~37 components.

**Architecture:** 7 independent tasks: (1) rendering bug fixes, (2) missing states, (3) event leaks, (4) CSS token replacement (with sub-tasks), (5) data-testid, (6) error handling, (7) animations + testid dedup.

**Tech Stack:** React 19, TypeScript, @fluentui/react-components, Fluent 2 design tokens

---

### Task 1: 渲染逻辑 Bug 修复 (B1-B4)

**Files:**
- Modify: `frontend/src/components/layout/ResizablePanel.tsx` (P3-1)
- Modify: `frontend/src/components/batch/BatchProgress.tsx` (P3-2)
- Modify: `frontend/src/components/pipeline/DagEdge.tsx` (P3-3)
- Modify: `frontend/src/components/pipeline/PipelineEditor.tsx` (P3-4)

**P3-1: ResizablePanel isAnimating** — Add `transitionend` cleanup via useEffect:
```typescript
useEffect(() => {
  const el = panelRef.current;
  if (!el || !isAnimating) return;
  const onEnd = () => setIsAnimating(false);
  el.addEventListener('transitionend', onEnd);
  return () => el.removeEventListener('transitionend', onEnd);
}, [isAnimating]);
```

**P3-2: BatchProgress fmtTimer** — Fix copy-paste bug:
```typescript
// Change from: return `${m}:${s}:${s}`;
// To: 
if (h <= 0) return `${m}:${s}`;
return `${h}:${m}:${s}`;
```

**P3-3: DagEdge @keyframes** — Add 0% state:
```css
@keyframes computingPath {
  0% { stroke-dashoffset: 0; }
  to { stroke-dashoffset: -9; }
}
```

**P3-4: PipelineEditor drag interference** — Add isDraggingRef guard:
```typescript
const isDraggingRef = useRef(false);
// onDragStart: isDraggingRef.current = true;
// onDragStop: isDraggingRef.current = false;
// In sync useEffect: if (isDraggingRef.current) return;
```

- [ ] **Commit:** `fix(components): fix ResizablePanel animation, BatchProgress timer, DagEdge keyframes, PipelineEditor drag sync`

---

### Task 2: 状态覆盖缺口 (P3-5, P3-6, P3-7)

**Files:**
- Modify: `frontend/src/components/gallery/GalleryCard.tsx` (P3-5)
- Modify: `frontend/src/components/plugin-browser/PluginBrowser.tsx` (P3-6)
- Modify: `frontend/src/components/preview/PreviewView.tsx` (P3-7)

**P3-5: GalleryCard** — Add skeleton when no thumbnail:
```tsx
{!thumbnailUrl && <Skeleton />}
{thumbnailUrl && <img src={thumbnailUrl} />}
```

**P3-6: PluginBrowser** — Add loading state with Spinner:
```tsx
if (isLoading) return <Spinner />;
```

**P3-7: PreviewView** — Add loading indicator when activeFileId set but no image; derive aspect ratio from image dimensions.

- [ ] **Commit:** `fix(components): add loading states to GalleryCard, PluginBrowser, PreviewView`

---

### Task 3: 事件泄漏修复 (P3-8)

**Files:**
- Modify: `frontend/src/components/layout/Splitter.tsx`

**P3-8:** Move mousemove/mouseup listeners to useEffect with cleanup:
```typescript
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
```

- [ ] **Commit:** `fix(components): fix Splitter event listener leak`

---

### Task 4: CSS 令牌替换 (P3-9 ~ P3-23)

**Files:**

| # | 文件 | 替换内容 |
|---|------|---------|
| 9 | `layout/TitleBar.tsx` | ~30 硬编码 hex → `var(--neutralBg1)`, `var(--neutralStroke1)`, `var(--brandFg1)`, `var(--neutralFg1)`, `var(--neutralFg3)`, `var(--neutralFg4)` |
| 10 | `layout/StatusBar.tsx` | ~15 硬编码 hex → `var(--neutralBg1)`, `var(--neutralStroke1)`, `var(--neutralFg2)`, `var(--successFg)`, `var(--warningFg)`, `var(--dangerFg)` |
| 11 | `pipeline/DagNode.tsx` | ~10 hex → `var(--neutralBg2)`, `var(--neutralStroke2)`, `var(--shadow4)`, `var(--successFg)`, `var(--brandFg1)` |
| 12 | `pipeline/PipelineToolbar.tsx` | ~8 hex → token 等价 |
| 13 | `pipeline/PipelineEditor.tsx` | `#141414` → `var(--neutralBg1)` |
| 14 | `pipeline/DagEdge.tsx` | `#479ef5` → `var(--brandFg1)` |
| 15 | `shared/Modal.tsx` | overlay/dialog bg/border/radius → tokens |
| 16 | `shared/Spinner.tsx` | border colors → `var(--neutralStroke1)`, `var(--brandFg1)` |
| 17 | `shared/Badge.tsx` | variant colors → `var(--warningFg)`, `var(--successFg)`, `var(--dangerFg)` |
| 18 | `shared/Skeleton.tsx` | `#292929` → `var(--neutralBg3)` |
| 19 | `plugin-browser/*.tsx` | 3 个文件背景/文字/边框 → tokens |
| 20 | `batch/*.tsx` | `#ff453a` → `var(--dangerFg)`, `#479ef5` → `var(--brandFg1)` |
| 22 | `styles/dag.css` | 旧 token 变量 → Fluent 2 变量 |
| 23 | `widgets/CurveWidget.tsx` | canvas ctx 颜色 → Fluent 2 |

- [ ] **Commit:** `fix(css): replace ~80 hardcoded colors with design tokens across 11 components`

---

### Task 5: data-testid 补全

**Files:** ~37 组件，每个在顶层容器加 `data-testid="kebab-case-name"`

**分组示例：**
- `layout/ResizablePanel` → `data-testid="resizable-panel"`
- `layout/Splitter` → `data-testid="splitter"`
- `pipeline/DagEdge` → `data-testid="dag-edge"`
- `widgets/SliderWidget` → `data-testid="slider-widget"`
- `shared/ContextMenu` → `data-testid="context-menu"`
- 全部 37 个组件按 spec §2.2 清单

**P3-28 重复 testid 修复：**
- `ImageList.tsx` → `data-testid="image-list"`
- `FilmstripEmptyState.tsx` → 保留 `data-testid="filmstrip-empty"`

- [ ] **Commit:** `test(components): add data-testid to 37 components, fix duplicate`

---

### Task 6: 错误处理补全 (P3-25~P3-27)

**Files:**
- Modify: `frontend/src/stores/useFilmstripStore.ts` — 6 个 groups 方法
- Modify: `frontend/src/stores/usePipelineStore.ts` — 13 个方法
- Modify: `frontend/src/stores/useBatchStore.ts` — 4 个方法

每个方法加 try/catch 包裹 API 调用，错误已在 ApiClient 中触发 Toast，这里做状态回滚。

- [ ] **Commit:** `fix(stores): add try/catch to 23 store methods`

---

### Task 7: 动画去重 + 清理 (P3-24)

**Files:**
- Modify: `frontend/src/components/shared/Toast.tsx` — 删除 `@keyframes slideIn`
- Modify: `frontend/src/components/shared/Skeleton.tsx` — 删除 `@keyframes pulse`  
- Modify: `frontend/src/components/shared/Spinner.tsx` — 删除 `@keyframes spin`

这些动画已在 `styles/tokens.css` 定义，组件只需使用 `animationName` 引用。

- [ ] **Commit:** `fix(styles): remove duplicate keyframes, reference tokens.css definitions`
