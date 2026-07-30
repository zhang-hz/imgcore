# Frontend Components Review

**Scope:** 13 component groups under `src/components/`

---

## Defects (Bugs, Race Conditions, Incorrect Behavior)

### B1. layout/ResizablePanel: `isAnimating` set to `true`, never reset to `false`

- **Files:** `layout/ResizablePanel.tsx:73,99`
- **Description:** `setIsAnimating(true)` is called in `handleCollapseToggle` but never reset to `false`. After the first collapse, the `panelAnimating` class remains permanently regardless of subsequent resize operations. The collapsing animation class should be cleared via a `transitionend` event or a `useEffect` cleanup.

### B2. batch/BatchProgress: Copy-paste bug -- `s` used twice instead of `m` and `s` in fmtTimer

- **Files:** `batch/BatchProgress.tsx:114-120`
- **Description:** When `h <= 0`, the format string produces `MM:SS:SS`:
  ```typescript
  return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  ```
  Expected output is `MM:SS` (two segments) or at least correct `HH:MM:SS`.

### B3. pipeline/DagEdge: computingPath keyframe has only `to`, no `from` (0%)

- **Files:** `pipeline/DagEdge.tsx:15-21`
- **Description:** The `computingPath` @keyframes defines `to: { strokeDashoffset: -9 }` but has no `from` state. Needs `0%: { strokeDashoffset: 0 }` for reliable animation. Initial offset is browser-dependent.

### B4. pipeline/PipelineEditor: Store-to-ReactFlow sync effect overwrites mid-drag positions

- **Files:** `pipeline/PipelineEditor.tsx:99-169`
- **Description:** The `useEffect` at line 99 replaces React Flow's `nodes`/`edges` from store state on every store change. This causes issues during drag -- if the store updates for another reason (e.g. a tool-triggered node addition), React Flow's intermediate position synced before `onNodeDragStop` may be overwritten. This manifests as jank during live drags.
- **Inconsistency:** `handleNodesChange` calls `usePipelineStore.getState().removeNode(change.id)` on `change.type === 'remove'`, but `handleEdgesChange` does `state.setEdges(state.edges.filter(...))` instead of a symmetric `removeEdge` action.

---

## Missing data-testid Attributes

The following components entirely lack `data-testid` attributes:

**Group: layout/**
- `ResizablePanel`, `Splitter`, `EditLayout`, `BatchLayout`

**Group: filmstrip/**
- `FilmstripToolbar`, `MultiSelectBar`, `SortBar`, `SidebarHeader`

**Group: pipeline/**
- `DagEdge`

**Group: plugin-browser/**
- `PluginBrowser`, `PluginCard`, `PluginSearch`

**Group: panel/**
- `ContextBar`, `ControlPanel`, `ParamRow`, `ParamSection`, `PluginHeader`

**Group: widgets/**
- `SliderWidget`, `NumberWidget`, `EnumWidget`, `BoolWidget`, `TextWidget`, `FilePathWidget`, `CurveWidget`

**Group: batch/**
- `BatchQueueRow`, `BatchLog`, `StageProgress`

**Group: shared/**
- `Toast`, `ContextMenu`, `Modal`, `Skeleton`, `Spinner`, `Badge`

**Group: common/**
- `ErrorBoundary`, `OverrideDot`, `EmptyState`, `ConfirmDialog`, `StatusDot`

**Group: gallery/**
- `GalleryCard`

**Group: info/**
- `ExifView`, `HistogramView`, `RatingEditor`

**Total: 37 components/files**

---

## State Coverage Gaps (Loading/Empty/Error)

### S1. GalleryCard: Missing skeleton/loading fallback during thumbnail load

- **Files:** `gallery/GalleryCard.tsx`
- **Description:** When no thumbnail is available, `GalleryCard` does not show `<Skeleton>` -- unlike `ImageCard` which has a skeleton fallback. The user sees an empty element with CSS background (`var(--neutralBg2)`) but no loading indicator.

### S2. PluginBrowser: Missing loading state during initial fetch

- **Files:** `plugin-browser/PluginBrowser.tsx`
- **Description:** When plugins are being fetched, there is no loading state displayed. The empty state ("No plugins found") appears immediately even though data may be loading.

### S3. PreviewView: Missing loading indicator when `activeFileId` exists but image not yet rendered

- **Files:** `preview/PreviewView.tsx`
- **Description:** When `activeFileId` is present but the preview image has not loaded yet, no loading indicator is shown. The aspect ratio is hardcoded as `'16/9'` (line 166-170) which is unlikely to match actual image aspect ratios.

---

## Event Leak Risks

### E1. Splitter: Window mouse listeners not cleaned up if component unmounts mid-drag

- **Files:** `layout/Splitter.tsx:80-81`
- **Description:** `mousemove`/`mouseup` listeners are registered on `window` in `handleMouseDown`, but if the component unmounts during a drag, they are never cleaned up. A `useEffect` cleanup pattern would be more robust.

### E2. ContextMenu: setTimeout(0) leaves brief window if component unmounts before timer fires

- **Files:** `shared/ContextMenu.tsx:90`
- **Description:** `setTimeout(0)` is used to delay listener registration to prevent immediate close from same right-click. This is an established pattern but leaves a tiny window where the component could unmount before the timer fires. Minor issue.

---

## makeStyles / CSS-in-JS Issues

### M1. PluginCard: `.card:hover &` selector may not work across makeStyles instances

- **Files:** `plugin-browser/PluginCard.tsx:42`
- **Description:** The selector `.card:hover &` in a makeStyles/griffel nested class may not behave as expected across independent makeStyles calls. If the handle visibility doesn't toggle on hover, this should be tested.

### M2. ImageList and FilmstripEmptyState share same `data-testid="filmstrip-empty"`

- **Files:** `filmstrip/ImageList.tsx` and `FilmstripEmptyState.tsx`
- **Description:** Duplicate `data-testid` values on two different elements. Tests relying on `[data-testid="filmstrip-empty"]` may match the wrong element.

---

## Data Flow

### Architecture Assessment

- Components follow a consistent "props for data, store for actions" pattern. Deep prop chains like `ParamRow` → widgets are reasonable since these are pure presentational components.
- `PipelineEditor` is the only component with bi-directional sync complexity between React Flow node state and the store.
- `ImageList` and `GalleryGrid` filter/sort directly from store -- no prop drilling. OK.
- `PreviewView` uses hardcoded `16/9` aspect ratio which will not match most images. Should derive from actual image dimensions.

### Good Practices

- `ErrorBoundary`: Class component (correct for error boundaries). Logs via `componentDidCatch` and shows error information through toast store. Provides retry UI. OK.
- `InfoPanel`: All three states covered -- empty state when no selection, skeleton on loading, error message on failure. Uses abort flag for `useEffect` cleanup. Good.
- `Toast`: `@keyframes slideIn` defined in makeStyles. Renders via `createPortal` to `document.body`. API error listener cleaned up via `useEffect`. Correct.
- `TitleBar`: Comprehensive `data-testid` coverage (`titlebar`, `app-icon`, `app-title`, `mode-switch`, `switch-*`, `backend-indicator`, etc.)
