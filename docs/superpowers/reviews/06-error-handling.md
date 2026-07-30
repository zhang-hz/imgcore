# Error Handling Review

**Scope:** Backend `error.rs`, frontend `ApiClient`, `ErrorBoundary`, store error handling patterns, `Toast.tsx`

---

## Backend Error Model

### Strengths

- All 57+ registered Tauri commands consistently return `ApiResult<T>` -- uniform across the codebase
- Error codes (strings) enable programmatic handling (e.g. `"file_not_found"`, `"no_active_pipeline"`, `"invalid_graph"`)
- `details: Option<serde_json::Value>` field allows extra JSON context
- Error conditions are correctly checked (file/node/edge not found, invalid params, duplicate edge, empty graph)

### Weaknesses

- `ApiError` does not implement `Display` or `std::error::Error`. Tauri's serialization bridge doesn't require these, but it's non-standard in the Rust ecosystem -- any `?` propagation outside `ApiError` would fail to compile
- Some commands (`files_histogram`, `files_metadata`) return stub/hardcoded data rather than propagating real errors -- though they do correctly return `Err` on `file_id` lookup failure

---

## Frontend API Error Handling

### Strengths

- Centralized `ApiClient` class wraps all Tauri `invoke` calls -- catches errors, logs to console, dispatches `CustomEvent('imgcore:api-error')`, then re-throws
- Event dispatch decouples error reporting from handling (Toast system listens independently)
- Re-throwing allows per-scenario `try/catch` for callers that need to handle specific errors
- All 7 API modules (`files`, `groups`, `operators`, `pipeline`, `batch`, `preview`, `settings`, `system`) go through this client

### Weaknesses

- **Network vs application errors not distinguished.** All errors treated identically. Frontend cannot tell if an error is a Tauri IPC fault (backend offline) or an application-level `ApiError` (file not found). Parsing the error string to distinguish is fragile.
- **Backend-offline errors contain Tauri internals.** `String(err)` when backend is offline produces messages with Tauri internal details, meaningless to end users.

---

## Store Error Handling Gaps

### Severity: High -- No try/catch at all

The following store methods have **zero error handling**. API call failures throw uncaught exceptions that propagate to the calling component.

**useBatchStore (4 methods):**
- `pauseBatchV2()`
- `resumeBatch()`
- `cancelBatchV2()`
- `retryItems()`

**useFilmstripStore (6 methods):**
- `createGroup()` -- also optimistically updates state, so on API failure, a phantom group exists in the store
- `renameGroup()`
- `removeGroup()`
- `addFilesToGroup()`
- `removeFilesFromGroup()`
- `setGroupColor()`

**usePipelineStore (13 methods):**
- `savePipelineAs()`, `loadPipeline()`, `addOpNode()`, `renameNodeV2()`, `duplicateNode()`, `toggleNode()`, `connectNodes()`, `disconnectNodes()`, `setNodeParams()`, `getNodeParams()`, `validate()`, `getStatus()`, `getLogs()`

### Severity: Medium -- Silent failures

**useAppStore:**
- `loadFiles()`: Swallows errors (`console.warn`, no re-throw, no toast) -- hides critical failures
- `removeFilesById()`: Swallows errors -- user thinks file was removed, but it wasn't

**useFilmstripStore:**
- `loadThumbnails()`, `loadGroups()`: Have try/catch but fail silently (`console.warn`) -- acceptable for non-critical operations

### Severity: Low -- Correct patterns

**useSettingsStore:**
- `loadSettings()`, `saveSettings()`: try/catch with proper logging and re-throw -- correct pattern

**usePipelineStore:**
- `saveGraph()`, `execute()`: Have try/catch + re-throw -- correct pattern

---

## ErrorBoundary Coverage

### Strengths

- In `App.tsx`, `ErrorBoundary` wraps all three main views (`<LibraryView>`, `<DevelopView>`, `<BatchView>`)
- Correctly catches render-phase exceptions and shows fallback UI with "Retry" button
- `componentDidCatch` attempts to push error toast via toast store, wrapped in its own try/catch to prevent cascading failure
- Supports optional `fallback` prop for custom rendering

### Weakness

- Only catches render-phase errors -- async API errors escape (expected React behavior, but worth noting)

---

## Toast Error Display

### Strengths

- `ToastContainer` listens for `imgcore:api-error` events and auto-displays error toasts
- Centralized notification for API errors -- no per-component manual toast calls needed
- Supports undo/retry action buttons
- Deduplication by title prevents flooding
- Auto-slide animation

### Weakness

- Toast messages are raw `String(err)` -- user-unfriendly. E.g. "Error invoking RPC: Backend method 'pipeline.save' not found" is meaningless to end users
- No distinction between "operation failed" vs "system error" -- backend problems and request errors look identical

---

## Backend-to-Frontend Error Propagation

### Pipeline

Tauri command returns `Err(ApiError)` → Tauri runtime serializes to JS exception → `ApiClient.invoke()` catches → dispatches `imgcore:api-error` event → `ToastContainer` shows toast

### Strengths

- End-to-end path is complete and functional
- `ApiError.code` field available for programmatic error handling on frontend (currently unused)

### Weaknesses

- `ApiError` has `code` and `details` fields, but frontend never parses them -- all errors are reduced to `String(err)` in the toast. If the frontend parsed the `ApiError` JSON, it could render richer error messages and take different actions per error type

---

## Key Findings Summary

| Issue | Severity | Location |
|-------|----------|----------|
| 8+ store methods have no try/catch at all | High | `useBatchStore` (4 methods), `useFilmstripStore` (6 methods), `usePipelineStore` (13 methods) |
| Silent swallow of critical operation errors | Medium | `useAppStore.loadFiles()`, `useAppStore.removeFilesById()` |
| Network vs application errors not distinguished | Medium | `ApiClient` treats all errors identically |
| Raw error strings exposed to users | Medium | `Toast.tsx` -- raw `String(err)` shown to user |
| `createGroup` optimistic update commits state before API returns | Medium | `useFilmstripStore` -- phantom group persists on API failure |
| `Display`/`Error` traits not implemented for backend `ApiError` | Low | `error.rs` -- doesn't affect Tauri but non-standard |
| `ApiError.code`/`details` not parsed on frontend | Low | Information loss -- frontend gets `String(err)` only |
