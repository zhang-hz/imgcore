# CSS & Design Review

**Scope:** `src/styles/`, all component makeStyles, color token usage

---

## Theme Systems: Three Parallel Approaches

The codebase uses three different styling approaches, often adjacent to each other:

| Approach | Examples | Usage |
|----------|----------|-------|
| **Fluent tokens** | `tokens.colorNeutralBackground1` | Newer components: SortBar, EditLayout, BatchLayout, PreviewView, SettingsDialog, ParamRow, PluginHeader, ParamSection, ContextBar, BatchControls, BatchQueue, BatchQueueRow, BatchProgress, BatchLog, StageProgress, ResizablePanel |
| **CSS custom properties (var(--xxx))** | `var(--neutralBg3)`, `var(--brandFg1)` | Older/bridging components: ContextMenu, Toast, ImageCard, FilterBar, GalleryCard, GroupChips, SidebarHeader, MultiSelectBar, InfoPanel, ExifView, FilmstripToolbar, EmptyState, OverrideDot, StatusDot |
| **Hardcoded hex colors** | `'#1f1f1f'`, `'#479ef5'` | Many components (detailed below) |

---

## Hardcoded Colors: ~80 Values Across 11 Components

### TitleBar (all colors hardcoded)
- **Files:** `layout/TitleBar.tsx:13-106`
- Background `#141414`, border `#383838`, accent `#479ef5`, text `#f5f5f5`/`#6e6e6e`/`#505050`. Nearly 30 hardcoded color values that should be token variables.

### StatusBar (all colors hardcoded)
- **Files:** `layout/StatusBar.tsx:12,13,16,87`
- Background `#141414`, border `#383838`, text `#adadad`, indicator colors `#54b054`/`#d59900`/`#d13447`. Nearly 15 hardcoded colors.

### DagNode (all colors hardcoded)
- **Files:** `pipeline/DagNode.tsx:25,26,112-114`
- Background `#1f1f1f`, border `#4a4a4a`, shadow `0 2px 8px rgba(0,0,0,0.3)` (should be `var(--shadow4)`), handle colors `#1f1f1f`/`#54b054`/`#479ef5`. 10+ hardcoded colors.

### PipelineToolbar (all colors hardcoded)
- **Files:** `pipeline/PipelineToolbar.tsx:12,13`
- Background `#1f1f1f`, border `#383838`, colors `#6e6e6e`/`#adadad`/`#292929`/`#505050`/`#479ef5`/`#d13447`.

### PipelineEditor (all colors hardcoded)
- **Files:** `pipeline/PipelineEditor.tsx:31`
- Background `#141414` (should be `var(--neutralBg1)`).

### DagEdge (all colors hardcoded)
- **Files:** `pipeline/DagEdge.tsx:8`
- Stroke color `#479ef5` (should be `var(--brandFg1)`).

### Modal (all colors hardcoded)
- **Files:** `shared/Modal.tsx:9,16-19`
- Overlay `rgba(0,0,0,0.55)`, dialog background `#1f1f1f` (should be `var(--neutralBg2)`), border `#383838` (should be `var(--neutralStroke1)`), border radius `'12px'` (should be `var(--radiusXLarge)`).

### Spinner (all colors hardcoded)
- **Files:** `shared/Spinner.tsx:8-9`
- Border `#383838` (should be `var(--neutralStroke1)`), `borderTopColor: '#479ef5'` (should be `var(--brandFg1)`).

### Badge (all colors hardcoded)
- **Files:** `shared/Badge.tsx:17-30`
- All variant colors hardcoded: `#333333`, `#6e6e6e`, `#d59900`, `#54b054`, `#d13447` with corresponding background opacity values.

### Skeleton (all colors hardcoded)
- **Files:** `shared/Skeleton.tsx:6-7`
- Background `#292929` (should be `var(--neutralBg3)`), `borderRadius: '4px'` (should be `var(--radiusMedium)`).

### PluginCard (all colors hardcoded)
- **Files:** `plugin-browser/PluginCard.tsx:27,40-42,60`
- Hover background `#292929`, text colors `#f5f5f5`/`#6e6e6e`/`#505050`, selected state inline styles.

### PluginBrowser (all colors hardcoded)
- **Files:** `plugin-browser/PluginBrowser.tsx:13-36`
- Border `#383838`, background `#1f1f1f`, colors `#6e6e6e`/`#505050`.

### PluginSearch (all colors hardcoded)
- **Files:** `plugin-browser/PluginSearch.tsx:6-13`
- Background `#1f1f1f`, text `#f5f5f5`, border `#383838`, placeholder `#505050`, focus `#479ef5`.

### Batch components (mixed hardcoded)
- **Files:** `batch/BatchQueueRow.tsx:19-116`, `batch/BatchProgress.tsx:65-86`, `batch/StageProgress.tsx:28-31`, `batch/BatchLog.tsx:53-54`
- Processing `#479ef5`, success `#54b054`, error `#ff453a` (uses old error color `#ff453a` instead of new `#d13447`), progress bars.

### ImageList
- **Files:** `filmstrip/ImageList.tsx:33`
- `color: '#505050'`.

---

## Semantic Color Inconsistency: New vs Old Palettes

| Semantic | New Fluent 2 Token | Old Token | Common Hardcoded |
|----------|-------------------|-----------|------------------|
| Accent/brand | `--brandFg1: #479ef5` | `--color-accent: #4a9eff` | `#479ef5` (matches new) |
| Success | `--successFg: #54b054` | `--color-success: #34c759` | `#54b054` |
| Error/danger | `--dangerFg: #d13447` | `--color-error: #ff453a` | `#ff453a` (old) or `#d13447` (new) |
| Warning | `--warningFg: #d59900` | `--color-warning: #ff9f0a` | `#d59900` (matches new) or `#eab308` (RatingEditor) |

Batch components (`BatchQueueRow`, `BatchProgress`) use the old error color `#ff453a` while the new danger color is `#d13447`.

---

## Border Radius Inconsistency

| Semantic | Token | Modal | Skeleton | Badge (chip) | Badge (dot) |
|----------|-------|-------|----------|--------------|-------------|
| Small | `--radiusSmall: 2px` | -- | -- | `2px` ✅ | `2px` ✅ |
| Medium | `--radiusMedium: 4px` | -- | `4px` ✅ | -- | -- |
| Large | `--radiusLarge: 8px` | -- | -- | `8px` ✅ | -- |
| XLarge | `--radiusXLarge: 12px` | `12px` ✅ | -- | -- | -- |

Modal uses hardcoded `'12px'` which matches the token value, but doesn't reference the variable.

---

## Animation Duplication

`tokens.css` defines four animations (`fadeIn`, `slideIn`, `pulse`, `spin`), three of which are redefined in components via `makeStyles` `@keyframes`:

- **`slideIn`** -- `tokens.css:72-75` AND `Toast.tsx:30-33` -- duplicated
- **`pulse`** -- `tokens.css:77-80` AND `Skeleton.tsx:8-11` -- duplicated
- **`spin`** -- `tokens.css:82-85` AND `Spinner.tsx:12-14` -- duplicated

Other components (DagNode, StatusDot, BatchQueueRow, etc.) define their own inline keyframe animations, which are not duplicates.

---

## DAG CSS Uses Legacy Tokens

- **Files:** `styles/dag.css`
- Extensively uses legacy tokens (`var(--color-bg-secondary)`, `var(--color-accent)`, `var(--color-text-primary)`, etc.) instead of new Fluent 2 tokens (`var(--neutralBg2)`, `var(--brandFg1)`, `var(--neutralFg1)`, etc.).

---

## CurveWidget Canvas Uses Legacy Tokens + Fallbacks

- **Files:** `widgets/CurveWidget.tsx:74-136`
- Uses legacy CSS variables in `ctx.fillStyle`/`ctx.strokeStyle` calls (`var(--color-bg-tertiary)`, `var(--color-accent)`, `var(--color-canvas-grid)`) with fallback values (`#2e2e34`, `#4a9eff`, `#252529`).

---

## Light Theme Missing

- Token system defines dark theme only. `theme.css` sets `--color-bg-primary: #1a1a1e` (dark), and all token values are dark-oriented.
- `SettingsDialog.tsx:138` provides light/system theme options, but no corresponding CSS variables exist -- light theme cannot render.

---

## Components Consistently Using Tokens (Good Practice)

These components correctly use Fluent tokens or CSS custom properties without hardcoded colors:

`ContextMenu`, `Toast`, `ImageCard`, `FilterBar`, `GalleryCard`, `GroupChips`, `SidebarHeader`, `MultiSelectBar`, `InfoPanel`, `ExifView`, `HistogramView`, `RatingEditor`, `SortBar`, `FilmstripPanel`, `EditLayout`, `BatchLayout`, `PreviewView`, `SettingsDialog`, `ParamRow`, `PluginHeader`, `ParamSection`, `ContextBar`, `BatchControls`, `BatchQueue`, `ResizablePanel`, `Splitter`

---

## Key Issues Summary

1. **11 components nearly entirely hardcoded colors** (TitleBar, StatusBar, DagNode, PipelineToolbar, PluginCard, PluginBrowser, PluginSearch, Badge, Spinner, Skeleton, Modal) -- approximately 80 hardcoded color values total.
2. **3 components mix old and new tokens** (BatchQueueRow, BatchProgress, StageProgress use `#ff453a` instead of `var(--dangerFg)`).
3. **DAG CSS still uses legacy tokens** instead of Fluent 2 system.
4. **Animation duplication** -- `slideIn`, `pulse`, `spin` defined in `tokens.css` and redefined in components.
5. **Light theme does not exist** -- option exists in settings but no CSS variables defined.
6. **`CurveWidget` Canvas rendering** references CSS custom properties from JS (using legacy names with fallbacks).
7. **3 parallel styling approaches** (Fluent tokens, CSS custom properties, hardcoded values) make maintenance and theming difficult.
