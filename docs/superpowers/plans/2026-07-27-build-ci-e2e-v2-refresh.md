# Build/CI/E2E V2 Refresh 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix TypeScript/build errors, add `data-testid` attributes to ~35 V2 components, and update 10 E2E test files to match the new V2 UI.

**Architecture:** Three independent work streams: (1) build fixes (TSC + Vite), (2) data-testid injection across all component groups, (3) E2E test selector updates. Each stream produces independently testable results.

**Tech Stack:** React 19, TypeScript 5.6, Vite 5.4, Playwright 1.62

---

## Global Constraints

- **data-testid naming:** `kebab-case` only (e.g. `filmstrip-panel`, `dag-editor`)
- **data-testid placement:** On the top-level container div of each component's render output
- **Mode names:** `'library' | 'develop' | 'batch'` (NOT `'edit'`)
- **App name:** `'PhotoPipeline'` (NOT `'imgcore'`)
- **E2E test structure:** Preserve all test logic and assertions — only update selectors and text values
- **Build verification:** `npx tsc --noEmit` must pass, `npx vite build` must pass, `npx vitest run` must pass

---

### Task 1: Fix TypeScript Error + Vite Chunk Config

**Files:**
- Modify: `frontend/src/components/plugin-browser/PluginCard.tsx`
- Modify: `frontend/vite.config.ts`

**Interfaces:**
- Consumes: `OperatorDescriptor` from `frontend/src/types/operator.ts`
- Produces: `PluginDragData` type consumed by `PipelineEditor.tsx`

- [ ] **Step 1: Add PluginDragData type to PluginCard.tsx**

Edit `frontend/src/components/plugin-browser/PluginCard.tsx` — add the exported type interface after the imports:

```typescript
import { useDraggable } from '@dnd-kit/core';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';
import type { OperatorDescriptor } from '../../types/operator';

// Drag data payload for PluginBrowser → DAG Editor DnD
export interface PluginDragData {
  type: 'plugin'
  opId: string
  category: string
  icon: string
  displayName: string
}
```

- [ ] **Step 2: Verify TSC passes**

```bash
cd frontend && npx tsc --noEmit
```
Expected: 0 errors.

- [ ] **Step 3: Add manualChunks to vite.config.ts**

Edit `frontend/vite.config.ts`:

```typescript
  build: {
    target: ['es2021', 'chrome100', 'safari13'],
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_DEBUG,
    rollupOptions: {
      output: {
        manualChunks: {
          'vendor-react': ['react', 'react-dom'],
          'vendor-flow': ['@xyflow/react'],
        },
      },
    },
  },
```

- [ ] **Step 4: Verify build**

```bash
cd frontend && npx vite build 2>&1 | grep -E "built|chunk"
```
Expected: Build succeeds, chunk size warning should be resolved.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/components/plugin-browser/PluginCard.tsx frontend/vite.config.ts
git commit -m "fix(build): add PluginDragData type, split vendor chunks"
```

---

### Task 2: Add data-testid to Layout Components

**Files:**
- Modify: `frontend/src/components/layout/TitleBar.tsx`
- Modify: `frontend/src/components/layout/StatusBar.tsx`

- [ ] **Step 1: Add data-testid to TitleBar.tsx**

Add `data-testid` attributes to the existing JSX elements:

```tsx
// TitleBar container
<div className={styles.titleBar} data-tauri-drag-region data-testid="titlebar">

// App icon + name
<div className={styles.appIcon} data-testid="app-title">◆</div>

// Mode switch container
<div className={styles.modeSwitch} data-testid="mode-switch">

// Each mode tab button
<button key="library" data-testid="switch-library" ...>Library</button>
<button key="develop" data-testid="switch-develop" ...>Develop</button>
<button key="batch"   data-testid="switch-batch"   ...>Batch</button>

// Backend indicator
<div className={styles.backendIndicator} data-testid="backend-indicator">

// Settings button
<button data-testid="settings-button" ...>⚙</button>
```

- [ ] **Step 2: Add data-testid to StatusBar.tsx**

```tsx
// StatusBar container
<div className={styles.statusBar} data-testid="status-bar">

// Backend status text
<span data-testid="backend-status">Backend Ready</span>

// Mode tag
<span className={styles.modeTag} data-testid="status-mode">Develop</span>

// File count
<span data-testid="file-count">12 images</span>
```

- [ ] **Step 3: Verify TSC passes**

```bash
cd frontend && npx tsc --noEmit
```

- [ ] **Step 4: Commit**

```bash
git add frontend/src/components/layout/
git commit -m "test(layout): add data-testid to TitleBar and StatusBar"
```

---

### Task 3: Add data-testid to Filmstrip/Gallery/Info Components

**Files:**
- Modify: `frontend/src/components/filmstrip/FilmstripPanel.tsx`
- Modify: `frontend/src/components/filmstrip/ImageCard.tsx`
- Modify: `frontend/src/components/filmstrip/ImageList.tsx`
- Modify: `frontend/src/components/filmstrip/GroupChips.tsx`
- Modify: `frontend/src/components/filmstrip/EmptyState.tsx`
- Modify: `frontend/src/components/filmstrip/FilterBar.tsx`
- Modify: `frontend/src/components/gallery/GalleryGrid.tsx`
- Modify: `frontend/src/components/info/InfoPanel.tsx`

- [ ] **Step 1: Add data-testid to Filmstrip components**

```tsx
// FilmstripPanel.tsx container
<div className={styles.filmstrip} data-testid="filmstrip-panel">

// ImageCard.tsx — each card
<div className={styles.card} data-testid="image-card">

// ImageList.tsx — empty state
<div className={styles.empty} data-testid="filmstrip-empty">

// GroupChips.tsx container
<div className={styles.container} data-testid="group-chips">

// FilterBar.tsx — search input
<input data-testid="filter-search" ... />

// GalleryGrid.tsx container
<div className={styles.container} data-testid="gallery-grid">

// InfoPanel.tsx container
<div className={styles.panel} data-testid="info-panel">
```

- [ ] **Step 2: Verify TSC + tests pass**

```bash
cd frontend && npx tsc --noEmit && npx vitest run
```

- [ ] **Step 3: Commit**

```bash
git add frontend/src/components/filmstrip/ frontend/src/components/gallery/ frontend/src/components/info/
git commit -m "test(filmstrip): add data-testid to filmstrip/gallery/info components"
```

---

### Task 4: Add data-testid to DAG/Plugin/Parameter Components

**Files:**
- Modify: `frontend/src/components/pipeline/PipelineEditor.tsx`
- Modify: `frontend/src/components/pipeline/PipelineToolbar.tsx`
- Modify: `frontend/src/components/pipeline/DagNode.tsx`
- Modify: `frontend/src/components/pipeline/PipelineSaveDialog.tsx`
- Modify: `frontend/src/components/panel/ParameterPanel.tsx`
- Modify: `frontend/src/components/panel/ExpressionEditor.tsx`
- Modify: `frontend/src/components/preview/PreviewView.tsx`

- [ ] **Step 1: Add data-testid to DAG components**

```tsx
// PipelineEditor.tsx container
<div className={styles.canvas} data-testid="dag-editor">

// PipelineToolbar.tsx container
<div className={styles.toolbar} data-testid="pipeline-toolbar">

// DagNode.tsx — each node
<div className={styles.node} data-testid="dag-node">

// PipelineSaveDialog.tsx
<div data-testid="pipeline-save">

// ParameterPanel.tsx
<div className={styles.panel} data-testid="parameter-panel">
// Empty state:
<div className={styles.empty} data-testid="params-empty">

// ExpressionEditor.tsx
<div className={styles.editor} data-testid="expression-editor">

// PreviewView.tsx
<div className={styles.canvas} data-testid="preview-canvas">
// Empty state:
<div className={styles.empty} data-testid="preview-empty">
```

- [ ] **Step 2: Verify TSC + tests**

```bash
cd frontend && npx tsc --noEmit && npx vitest run
```

- [ ] **Step 3: Commit**

```bash
git add frontend/src/components/pipeline/ frontend/src/components/panel/ frontend/src/components/preview/
git commit -m "test(dag): add data-testid to DAG/panel/preview components"
```

---

### Task 5: Add data-testid to Batch/Settings Components

**Files:**
- Modify: `frontend/src/components/batch/BatchQueue.tsx`
- Modify: `frontend/src/components/batch/BatchProgress.tsx`
- Modify: `frontend/src/components/batch/BatchControls.tsx`
- Modify: `frontend/src/components/settings/SettingsDialog.tsx`

- [ ] **Step 1: Add data-testid to Batch components**

```tsx
// BatchQueue.tsx container
<div className={styles.container} data-testid="batch-queue">
// Empty state:
<div className={styles.empty} data-testid="batch-queue-empty">

// BatchProgress.tsx container
<div className={styles.container} data-testid="batch-progress">

// BatchControls.tsx (BatchParams) container
<div className={styles.container} data-testid="batch-params">
```

- [ ] **Step 2: Add data-testid to SettingsDialog.tsx**

```tsx
// SettingsDialog.tsx — dialog container
<div className={styles.dialog} data-testid="settings-dialog">

// Tab buttons:
<button data-testid="settings-tab-general">General</button>
<button data-testid="settings-tab-backend">Backend</button>
<button data-testid="settings-tab-output">Output</button>
<button data-testid="settings-tab-advanced">Advanced</button>
```

- [ ] **Step 3: Verify TSC + tests**

```bash
cd frontend && npx tsc --noEmit && npx vitest run
```

- [ ] **Step 4: Commit**

```bash
git add frontend/src/components/batch/ frontend/src/components/settings/
git commit -m "test(batch,settings): add data-testid to batch/settings components"
```

---

### Task 6: Update E2E Tests for V2

**Files:**
- Modify: `frontend/e2e/specs/01-app.spec.ts`
- Modify: `frontend/e2e/specs/02-file-filmstrip.spec.ts`
- Modify: `frontend/e2e/specs/03-pipeline.spec.ts`
- Modify: `frontend/e2e/specs/04-params.spec.ts`
- Modify: `frontend/e2e/specs/05-plugin-override.spec.ts`
- Modify: `frontend/e2e/specs/06-batch.spec.ts`
- Modify: `frontend/e2e/specs/07-results.spec.ts`
- Modify: `frontend/e2e/specs/08-errors.spec.ts`
- Modify: `frontend/e2e/specs/09-degradation.spec.ts`
- Modify: `frontend/e2e/specs/gui-v2.spec.ts`

- [ ] **Step 1: Bulk update all data-testid selectors to V2 values**

Execute a batch sed across all 10 spec files. Key replacements:

```bash
cd frontend/e2e/specs

# Mode names
sed -i 's/data-testid="switch-edit"/data-testid="switch-develop"/g' *.spec.ts
sed -i 's/toContainText('\''Edit'\'')/toContainText('\''Develop'\'')/g' *.spec.ts
sed -i 's/toContainText('\''imgcore'\'')/toContainText('\''PhotoPipeline'\'')/g' *.spec.ts

# Layout names
sed -i 's/data-testid="edit-layout"/data-testid="develop-view"/g' *.spec.ts

# Filmstrip
sed -i 's/data-testid="filmstrip-file-list"/data-testid="image-list"/g' *.spec.ts

# Pipeline/DAG
sed -i 's/data-testid="pipeline-canvas"/data-testid="dag-editor"/g' *.spec.ts
sed -i 's/data-testid="pipeline-toolbar"/data-testid="pipeline-toolbar"/g' *.spec.ts

# Batch operations
sed -i 's/data-testid="add-to-batch"/data-testid="send-to-batch"/g' *.spec.ts

# Settings tabs (if already existing)
sed -i 's/data-testid="tab-general"/data-testid="settings-tab-general"/g' *.spec.ts
sed -i 's/data-testid="tab-backend"/data-testid="settings-tab-backend"/g' *.spec.ts
```

- [ ] **Step 2: Update gui-v2.spec.ts for V2 routes**

Edit `frontend/e2e/specs/gui-v2.spec.ts`:

The test currently expects BatchView to render a `batch-queue-empty` element. Update route expectations:
- Mode 'library' → LibraryView is visible
- Mode 'develop' → DevelopView is in the DOM (PipelineEditor/Preview/ParameterPanel)
- Mode 'batch' → BatchView with queue/progress/params

Replace `[data-testid="batch-queue-empty"]` expectations with more appropriate assertions for the V2 layout structure.

- [ ] **Step 3: Verify test syntax and lint**

```bash
cd frontend && npx eslint e2e/specs/ --no-ignore 2>&1 | head -5 || true
```

- [ ] **Step 4: Commit**

```bash
git add frontend/e2e/specs/
git commit -m "test(e2e): update all E2E test selectors for V2 UI"
```

---

### Task 7: Final Verification

**Files:**
- Run checks across all modified files

- [ ] **Step 1: TypeScript check**

```bash
cd frontend && npx tsc --noEmit
```
Expected: 0 errors.

- [ ] **Step 2: Unit tests**

```bash
cd frontend && npx vitest run
```
Expected: 43/43 passed.

- [ ] **Step 3: Build**

```bash
cd frontend && npx vite build 2>&1 | grep -E "built|chunk|warning"
```
Expected: Build succeeds. No >500KB chunk warning.

- [ ] **Step 4: Git status verification**

```bash
git status
```
Expected: All changes from Tasks 1-6 are committed. No untracked changes.
