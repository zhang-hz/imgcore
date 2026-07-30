# Tests & CI Review

**Scope:** Unit tests (`*.test.ts`, `*.test.tsx`), E2E tests (`e2e/`), CI workflows (`.github/workflows/`), build scripts (`scripts/`)

---

## Unit Test Coverage

### Test files: 4 unit test files
- `App.test.tsx`
- `stores.test.ts`
- `widgets.test.tsx`
- Component tests under `components/`

### Covered stores
- `useAppStore` -- tests direct state mutations. Correct.
- `useFilmstripStore` -- tests direct state mutations. Correct.
- `usePipelineStore` -- tests direct state mutations. Correct.
- `useSettingsStore` -- tests direct state mutations. Correct.
- `useOverrideStore` -- tests direct state mutations. Correct.
- `useBatchStore` -- tests direct state mutations. Correct.

### Untested stores (real gaps)
- **`usePluginStore.ts`** -- No tests. Core plugin store (loading, categories, search) completely uncovered.
- **`useToastStore.ts`** -- No tests.

### Untested code areas
- **API layer** (`api/` directory) -- All Tauri calls globally mocked in `setup.ts`. Serialization, error handling, and retry logic never tested.
- **Hooks** (`useKeyboard`, `useStyles`, etc.) -- No tests.
- **Routing/view switching** -- `App.test.tsx` only tests `'develop'` mode, not `'library'` or `'batch'` view rendering.
- **Component edge cases** -- Empty states tested, but loading/error/skeleton states not covered in widget tests.
- **Accessibility tests** -- None.
- **Store integration scenarios** -- Each store tested in isolation. No tests verify cross-store interactions (e.g., `clearPipeline` setting `isDirty = false` across `useAppStore` and `usePipelineStore`).

---

## Test Correctness Assessment

### App.test.tsx
- `'renders without crashing'` -- Valid, ensures basic React rendering.
- `'renders the TitleBar with app name'` -- Checks for `'PhotoPipeline'` via `data-testid="app-title"`. Correct.
- `'renders the StatusBar mode indicator'` -- Checks text `'Develop'`. Default mode is `'develop'`, `MODE_LABELS` maps to `'Develop'`. Correct.
- `'renders DevelopView by default'` -- Checks for text `'PIPELINE'` which exists in `PipelineToolbar`. Correct.

### stores.test.ts
- `toggleMode` test starts from `'edit'` state -- differs from default store state (`'develop'`) but `beforeEach` resets it. Behavior matches source: `toggleMode()` switches between `'edit'` and `'batch'`.
- `undo/redo` test -- Calls `pushUndo()` (saves empty state), adds a node, then `undo()` (restores empty state). Source confirms pattern holds.
- `clearPipeline` test -- Source sets `nodes=[]`, `edges=[]`, `selectedNodeId=null`, calls `markClean()`. Correct.

### widgets.test.tsx
- `SliderWidget` test renders component but **never triggers `onChange`** -- only verifies rendering, not interaction.
- `BoolWidget` test correctly uses `fireEvent.click(toggle)` and verifies `onChange` called with `true`. Matches `BoolWidget.tsx:36`.

### FilmstripPanel.test.tsx
- Checks for "Import images to get started" -- text exists in `ImageList.tsx:141` (empty state). Correct.
- Checks for "Import" and "Sort" buttons -- assumes `FilmstripToolbar` renders these. Functionally reasonable.

### PipelineEditor.test.tsx
- Checks for `'PIPELINE'` text and buttons with titles `'Undo (Ctrl+Z)'` and `'Redo (Ctrl+Shift+Z)'`. Present in source.
- Checks for `'.react-flow'` CSS class -- implementation detail that could break if xyflow's internal class names change.

---

## CI Workflow Correctness

### ci-e2e.yml
- **Race condition in tauri-driver startup** (line 34): Starts with `&` + `sleep 3`. `global-setup.ts` has better polling for readiness, but the workflow starts the driver separately before setup, risking port conflicts or duplicate launch.
- **Double build risk** (lines 32-33): Workflow builds the app binary, then Playwright's global-setup (`global-setup.ts:19`) builds again if binary not found at expected path. If build directories differ due to caching, this triggers an unnecessary second build.
- **continue-on-error pattern** (line 42): Uses `continue-on-error: true` then manually checks step outcome and `exit 1`. GitHub Actions reports the workflow as successful despite `continue-on-error: true` -- though the `exit 1` does cause step failure. Works but is unconventional.

### ci-coverage.yml
- **Rust coverage only** -- No frontend (Vitest) coverage data collected. `lcov.info` only contains Rust coverage.
- **Missing WebKit GTK dependency** (line 15): `cargo llvm-cov --workspace` may fail due to Tauri dependencies requiring `libwebkit2gtk-4.1-dev`, which is not installed. Coverage job does not install WebKit GTK dependencies.
- **No coverage service upload** -- Report uploaded as build artifact only, not pushed to any coverage service (Codecov, Coveralls, etc.).

### ci-linux.yml
- Runs on multi-matrix (22.04, 24.04) and builds Tauri at lines 49-50. Line 22 correctly installs Tauri dependencies. Higher quality.

### fuzz.yml and sanitizers.yml
- Well-defined, correct toolchains (nightly for mutation testing), adequate fuzz targets for critical parsers.

### release.yml
- Line 23: `cargo tauri build` for `imgcore-tui` outputs artifacts in bundle subdirectory. Path glob at line 34 matches. Linux-only release.

---

## Build Script Correctness

### scripts/check.sh
- **Hardcoded total count** (line 7): `TOTAL=9` does not decrease when steps are skipped via `SKIP_FMT=1`, `SKIP_CLIPPY=1`, `SKIP_BUILD=1`, or `SKIP_LINT=1`. E.g. `SKIP_FMT=true SKIP_LINT=true ./scripts/check.sh` reports `x/9 checks passed` when only 7 ran. Numeric mismatch.

### scripts/test.sh
- `all` branch (lines 29-35): Runs Rust tests first, then frontend tests. Single crate selection (`rust`, `frontend`, `no-tauri`, `fuzz`) works correctly.

### scripts/release.sh
- **Uncached release build** (lines 46, 50): Calls `check.sh` before building, then runs `cargo build --release` independently. `check.sh` already ran `cargo build --workspace --all-targets` (non-release), so the release build compiles separately without reusing check's build artifacts.
- **Silent skip** (lines 56-59): Conditionally builds Tauri bundle if `cargo-tauri` is installed. If not installed, silently skips -- no warning.

### Makefile.toml
- **Missing dependency** (lines 54-57): `e2e-ui` task lacks the `build-release` dependency that `e2e` task has. If a user runs `cargo make e2e-ui` without building first, Playwright's global-setup tries to build synchronously, potentially timing out.
- `e2e` task (lines 48-50): Depends on `build-release`, then executes Playwright. global-setup picks up the already-built binary. Correct.

---

## E2E Selector Validity

### Selectors confirmed present in source

`[data-testid="titlebar"]`, `[data-testid="app-title"]`, `[data-testid="settings-button"]`, `[data-testid="mode-switch"]`, `[data-testid="switch-library"]`, `[data-testid="switch-develop"]`, `[data-testid="switch-batch"]`, `[data-testid="backend-indicator"]`, `[data-testid="filmstrip-panel"]`, `[data-testid="filmstrip-empty"]`, `[data-testid="pipeline-toolbar"]`, `[data-testid="dag-editor"]`

### Test-only injections (risk points)
- **`08-errors.spec.ts:43`**: `window.__TEST_ADD_FILES` -- test-only hook that may not exist in production build. If absent, `page.evaluate` call fails silently.
- **`09-degradation.spec.ts:38`**: `window.__SIMULATE_SCHEMA_ERROR` -- same pattern. Depends on test-only global variable.

---

## Missing Test Areas

1. **`usePluginStore`** -- No unit tests. Plugin loading, category search, error handling all uncovered.
2. **`useToastStore`** -- No tests.
3. **API mock accuracy** -- All Tauri calls globally mocked in `setup.ts`. Tests always get empty arrays. Result: backend errors, network timeouts, or partial data scenarios never simulated or tested.
4. **Keyboard shortcuts** -- `useKeyboard` hook untested. Shortcuts defined in `App.tsx:91-107` not tested in `App.test.tsx`.
5. **`ErrorBoundary` behavior** -- Wraps each view in `App.tsx` but no test verifies error boundary catches.
6. **ReactFlow integration** -- `PipelineEditor.test.tsx` tests canvas presence but not drag-and-drop operations (create/connect nodes).
7. **Settings dialog** -- E2E spec `gui-v2.spec.ts` tests settings dialog, but no unit test covers `SettingsDialog`.
8. **Frontend coverage reporting** -- `vitest run` runs in `ci-frontend.yml` and `ci-linux.yml` but coverage reports are not collected.

---

## Summary

### Major Issues
1. `ci-e2e.yml:34`: Race condition -- `tauri-driver` started via `&` + `sleep 3`. Should use same polling approach as `global-setup.ts`.
2. `ci-e2e.yml:32`: Workflow builds binary, `global-setup` also builds -- double build risk.
3. `scripts/check.sh:7`: `TOTAL=9` hardcoded -- misleading pass/total count when steps skipped.
4. `ci-coverage.yml:15`: Missing WebKit GTK dependency -- `cargo llvm-cov --workspace` may fail in coverage workflow.
5. Two production stores untested: `usePluginStore`, `useToastStore`.
6. E2E specs `09-degradation.spec.ts` and `08-errors.spec.ts` depend on test-only globals (`__TEST_ADD_FILES`, `__SIMULATE_SCHEMA_ERROR`) that may not be implemented in the built app.
