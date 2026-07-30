# PhotoPipeline Comprehensive Review Index

**Generated:** 2026-07-28
**Scope:** Full-stack review across 8 dimensions (Backend Rust, Frontend Stores, Frontend Components, Types & API, Events & Data Flow, Error Handling, CSS & Design, Tests & CI)

---

## Overall Codebase Health Score: **4 / 10**

The codebase is in an early/alpha state with significant structural issues. The backend has several critical data-loss bugs (state never persists, pipeline execution is a complete stub), and the frontend has fundamental type mismatches between the TypeScript API layer and the Rust backend that render most event-driven features and several API calls broken at runtime. Cross-cutting concerns (error handling, CSS consistency, test coverage) show work-in-progress patterns.

---

## Per-Dimension Health Scores

| Dimension | Score | Severity Distribution | Key Issue |
|-----------|-------|----------------------|-----------|
| Backend Rust | 3/10 | 5 critical, 9 high, 11 medium, 8 low | State persistence is entirely disconnected -- all mutations are volatile |
| Frontend Stores | 4/10 | 5 high, 8 medium, 8 low | Settings type mismatch corrupts data on every save/load round-trip |
| Frontend Components | 5/10 | 4 bugs, 37 missing data-testid, 3 loading gaps | ResizablePanel animation lock; BatchProgress timer format bug |
| Types & API | 3/10 | 5 critical, 7 medium | Event listener uses wrong type union -- all event payload fields undefined at runtime |
| Events & Data Flow | 4/10 | 2 high, 1 medium, 1 low | `api.listen<AppEvent>` incompatible with snake_case backend serialization |
| Error Handling | 5/10 | 1 high, 3 medium, 2 low | 8+ store methods lack any try/catch; silent failures on critical operations |
| CSS & Design | 4/10 | 7 major, 2 minor | 80+ hardcoded color values across 11 components; no light theme |
| Tests & CI | 5/10 | 6 medium, 2 low | 2 stores untested; double-build in E2E workflow; flaky tauri-driver startup |

---

## Top 10 Most Critical Findings

| Rank | Dimension | Finding | Severity | Impact |
|------|-----------|---------|----------|--------|
| 1 | Backend | `pipeline_save` never calls `wrapper.0.save()` -- all presets lost on crash | Critical | Data loss |
| 2 | Backend | No mutation command triggers persistence -- every state change is volatile | Critical | Data loss |
| 3 | Backend | `pipeline_execute` is a complete stub: `let _graph = ...;` discards immediately | Critical | No image processing |
| 4 | Backend | `AppStateHandle::Clone` creates independent subsystems instead of shared references | Critical | Shared state inconsistency |
| 5 | Types/API | `api.listen<AppEvent>` uses camelCase consumer types; backend sends snake_case -- all event fields are `undefined` | Critical | All event-driven features broken |
| 6 | Types/API | `ThumbnailReadyPayload.image_url` should be `image_id` (UUID vs string, different field name) | High | Thumbnails never display |
| 7 | Stores | Settings type mismatch: camelCase `AppSettings` cast to/from snake_case `Settings` corrupts data on every round-trip | High | Settings persistence corrupts data |
| 8 | Stores | V2 pipeline operations never call `markDirty()` -- edits silently lost on navigation | High | Data loss |
| 9 | Types/API | `pipelineApi.duplicateNode` sends `{nodeId, offset}` but backend expects `{sourceNodeId, positionX, positionY}` | High | API call always fails |
| 10 | Stores | `loadThumbnails` creates Object URLs without revocation -- memory grows unbounded | High | Browser crash in long sessions |

---

## Quick Wins (Can Fix in Minutes)

| # | Dimension | Finding | Fix |
|---|-----------|---------|-----|
| 1 | Backend | `pipeline_save` missing `save()` call | Add `wrapper.0.save().await` after pushing preset |
| 2 | Stores | `usePipelineStore.saveGraph` resets `created_at` every save | Preserve original `created_at`, only update `modified_at` |
| 3 | Components | `BatchProgress.fmtTimer` uses `s` twice instead of `m` and `s` → `MM:SS:SS` | Fix format string to `MM:SS` or correct `HH:MM:SS` |
| 4 | Components | `ResizablePanel`: `setIsAnimating(true)` never reset to `false` | Add `transitionend` handler or `useEffect` to clear |
| 5 | Store | `usePipelineStore.loadGraph` / `saveGraph` don't call `markClean()` | Call `markClean()` after load and save |
| 6 | Backend | `pipeline_duplicate_node` uses `"_position_x"`/`"_position_y"` flat keys instead of `"_position"` object | Align parameter structure with `pipeline_add_node` |
| 7 | Error | `useAppStore.loadFiles()` swallows errors silently | Add toast notification on failure |
| 8 | Tests | `scripts/check.sh` hardcodes `TOTAL=9` -- wrong count when steps skipped | Compute total dynamically |

---

## Strategic Issues (Need Design Discussion)

| # | Dimension | Issue | Discussion Points |
|---|-----------|-------|-------------------|
| 1 | Backend | Coarse-grained `RwLock<AppState>` causes contention during long operations | Split into finer-grained locks or use actor model per subsystem |
| 2 | Backend | Error codes are untyped strings -- no enum, no frontend autocomplete | Define shared enum or code-gen from Rust error enum |
| 3 | Types/API | `PipelineGraph` (React Flow format) vs `PersistedGraph` (backend format) are completely different structures | Define canonical serialization format; convert at boundary |
| 4 | Store | V1/V2 dual-state pattern across all stores -- duplicated data under different keys | Migrate away from V1 properties; single source of truth |
| 5 | CSS | Three parallel styling systems (Fluent tokens, CSS custom properties, hardcoded hex) | Standardize on Fluent 2 tokens; bulk-replace hardcoded colors |
| 6 | CI | E2E tests depend on `window.__TEST_ADD_FILES` / `__SIMULATE_SCHEMA_ERROR` globals | Design proper test injection API or mock backend |
| 7 | Backend | `state_path` is relative to cwd -- breaks in packaged Tauri app | Use `app.path()` API or configurable base path |
| 8 | Design | No light theme exists despite theme toggle in Settings | Define light-theme CSS variable overrides |

---

## File Index

| File | Content |
|------|---------|
| [00-INDEX.md](00-INDEX.md) | This file -- summary, scores, top findings |
| [01-backend-rust.md](01-backend-rust.md) | Backend Rust review (crates/imgcore-tui, imgcore-dag, imgcore-state) |
| [02-frontend-stores.md](02-frontend-stores.md) | Frontend Zustand stores review |
| [03-frontend-components.md](03-frontend-components.md) | Frontend React components review |
| [04-types-api.md](04-types-api.md) | Types & API layer review |
| [05-events-dataflow.md](05-events-dataflow.md) | Events & Data Flow review |
| [06-error-handling.md](06-error-handling.md) | Error handling review |
| [07-css-design.md](07-css-design.md) | CSS & Design review |
| [08-tests-ci.md](08-tests-ci.md) | Tests & CI review |
