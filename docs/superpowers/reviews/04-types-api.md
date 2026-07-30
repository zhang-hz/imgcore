# Types & API Review

**Scope:** `src/types/`, `src/api/`, `src/hooks/`

---

## Severity: Critical (Runtime Failures)

### C1. Event listener uses wrong type union -- all event payload fields undefined

- **Files:** `api/events.ts:27` vs `types/events.ts`
- **Description:** `api.listen<AppEvent>(...)` uses `AppEvent` union type with **camelCase** field names (e.g. `nodeId`, `imageId`, `fileId`). The Rust backend serializes via `#[serde(tag = "kind", rename_all = "snake_case")]` and sends **snake_case** fields (e.g. `node_id`, `image_id`, `file_id`). Every consumer accessing `payload.nodeId` gets `undefined`. `App.tsx:55-62` uses `as unknown as PayloadType` casts to bypass type checking -- a code smell confirming the base type is wrong.
- **Failure scenario:** All 6 event kinds affected. Batch progress events, preview updates, thumbnail ready events -- none of their fields are accessible through the typed listener.

### C2. ThumbnailReadyPayload: `image_url` should be `image_id`

- **Files:** `types/events.ts:82-87` (`ThumbnailReadyPayload`) vs Rust `events.rs:32-36` (`ThumbnailReady { image_id: Uuid }`)
- **Description:** Rust sends `image_id` (a UUID), but the TypeScript type declares `image_url: string` (a URL string). Different field name and different semantics. The store handler in `useFilmstripStore.ts:213-223` expects `image_url` but receives `image_id` -- thumbnails never display.
- **Failure scenario:** Every `thumbnail_ready` event: `payload.image_url` is `undefined`.

### C3. pipelineApi.duplicateNode sends wrong parameter names

- **Files:** `api/pipeline.ts` vs `pipeline.rs:346-375`
- **Description:** Frontend sends `{ nodeId, offset }` but backend expects `{ sourceNodeId, positionX, positionY }`. Parameters don't match: `nodeId` vs `sourceNodeId`, and `offset` (single value) vs `positionX`/`positionY` (two floats).
- **Failure scenario:** Every call to `pipeline.duplicateNode` fails because backend cannot deserialize the parameters.

### C4. operatorsApi.list return type has wrong fields

- **Files:** `types/operator.ts` (`OperatorDescriptor`) vs Rust `OpDescriptor`
- **Description:** Frontend expects `name` (string), `params: ParamSchema[]`, `inputPorts: string[]`, `outputPorts: string[]`. Backend returns `display_name` (not `name`), and does not return `params`, `inputPorts`, or `outputPorts` at the list level -- those are in `OperatorSchema` returned by `operators.schema`. All these fields are `undefined` at runtime.

### C5. pipelineApi.getGraph/setGraph/load return types are completely wrong

- **Files:** `types/pipeline.ts` (`PipelineGraph`) vs Rust `PersistedGraph`
- **Description:** Frontend `PipelineGraph` is designed for React Flow format (`{id, type, position, data, ...}`). Backend `PersistedGraph` has a different structure (`{format_version, nodes: [{id: u64, op_id, params}], edges: [{id, src, src_port, dst, dst_port}]}`). The return type annotation for `pipeline.get_graph`, `pipeline.set_graph`, and `pipeline.load` is entirely incorrect.

---

## Severity: High

### H1. AppSettings vs backend Settings: 6 non-overlapping fields, different naming conventions

- **Files:** `types/settings.ts` (`AppSettings`) vs Rust `Settings`
- **Description:** Backend has `preview_cache_mb`, `auto_clear_cache`, `worker_threads`, `gpu_acceleration`, `default_jpeg_quality`, `plugin_directory`, `log_level`, `max_log_size_mb` -- none of which exist in frontend `AppSettings`. Frontend has `autoSaveIntervalMs`, `thumbnailSize`, `showGrid`, `snapToGrid`, `gridSize` -- none of which exist in backend. `themeMode` (frontend) vs `theme` (backend) naming mismatch.

### H2. FileEntry missing `color_label`, has 7 backend-only fields

- **Files:** `types/image.ts` (`FileEntry`) vs Rust `FileEntry`
- **Description:** Frontend `FileEntry` has 7 extra fields backend doesn't return (`name`, `width`, `height`, `format`, `orientation`, `thumbnailUrl`, `image_info`, `has_override`). Missing `color_label` field. Backend's actual `FileEntry` has no `name` -- consumers must extract filename from `path`.

### H3. FileGroup has duplicate fields (camelCase + snake_case)

- **Files:** `types/image.ts` (`FileGroup`)
- **Description:** The type contains both `fileIds`/`createdAt` (camelCase legacy) and `file_ids`/`created_at` (snake_case v2). These are redundant. Backend only sends snake_case `file_ids`; one consumer may read `fileIds` (empty) while another reads `file_ids` (actual data).

### H4. OpCategoryKind mismatch with backend

- **Files:** `types/schema.ts` (`OpCategoryKind`) vs Rust string categories
- **Description:** Frontend: `'Input' | 'Output' | 'Filter' | 'Transform' | 'Geometry' | 'Color' | 'Metadata'`. Backend uses: `'Input'`, `'Transform'`, `'Color'`, `'Correct'`, `'Enhance'`, `'Metadata'`, `'Export'`. Missing: `'Correct'`, `'Enhance'`, `'Export'`. Extra: `'Output'`, `'Filter'`, `'Geometry'`.

### H5. ValidationIssue.node_id type: string vs u64

- **Files:** `types/pipeline.ts` (`ValidationIssue.node_id?: string`) vs Rust `ValidationIssue { node_id: Option<u64> }`
- **Description:** Frontend expects `string` for `node_id`, backend sends `u64` (number).

### H6. LogErrorEvent missing severity/timestamp fields

- **Files:** `types/events.ts` (`LogErrorEvent`) vs Rust `LogError { severity, timestamp }`
- **Description:** The V1 `LogErrorEvent` interface is missing `severity` and `timestamp` fields that backend sends (and that the V2 `LogErrorPayload` includes).

### H7. BatchFullStatus includes stages field that backend doesn't return

- **Files:** `types/api.ts` (`BatchFullStatus`) vs Rust `BatchFullStatus`
- **Description:** Frontend type includes `stages: StageProgress[]` which exists in runtime `BatchProgress` events but not in `batch.status` command response.

---

## API Layer Issues

### Missing command wrappers

- **`batch.params`**: No frontend wrapper in `batchApi` -- command exists on backend but inaccessible from frontend.
- **`system.geocode`**: No frontend wrapper in `systemApi` -- implemented as error-return stub on backend anyway.

### Parameter name mismatches

| API Call | Frontend sends | Backend expects |
|----------|---------------|-----------------|
| `pipeline.duplicateNode` | `{ nodeId, offset }` | `{ sourceNodeId, positionX, positionY }` |
| `files.histogram` | `{ fileId, bins }` | `{ file_id }` (bins not accepted) |

### Return type mismatches

| API Call | Frontend type | Actual backend return |
|----------|---------------|----------------------|
| `pipeline.getGraph` | `PipelineGraph` | `serde_json::Value` (PersistedGraph structure) |
| `pipeline.setGraph` | `string` | `Uuid` (serialized as string -- works) |
| `operators.list` | `OperatorDescriptor[]` | `OpDescriptor[]` (different field names) |
| `files.thumbnails` | `ArrayBuffer[]` | `Vec<SharedImage>` (JSON serialized, not binary) |
| `settings.get` | `Settings` (mixed case) | `Settings` (all snake_case) |

### `files.histogram` passes unused `bins` parameter

- **Files:** `api/files.ts`
- **Description:** Frontend passes `bins` parameter which backend never receives (only accepts `file_id: Uuid`). Parameter is silently ignored but type annotation is misleading.

---

## Hooks Issues

### Hk1. useTauriCommand: `options.args` object reference causes unnecessary recreation

- **Files:** `hooks/useTauriCommand.ts`
- **Description:** `options.args` is an object literal. Each parent re-render passes a new object reference, changing the dependency and recreating the `execute` callback. This doesn't break functionality but creates performance overhead. Suggestion: separate `args` from options as a direct parameter to `execute()`, or memoize via stable string serialization.

### Hk2. useTauriEvent / useAppEvents: Module-level singleton interferes on duplicate mount

- **Files:** `api/events.ts`
- **Description:** Module variable `let unlisten: (() => void) | null = null` is a single reference. If two components both mount `useAppEvents`, the second skips setup (`if (unlisten) return`), but when the first unmounts it calls `teardownEventListeners()`, nulling `unlisten` without the second unsubscribing. Correct usage is to call once at app root, but this is not enforced.

### Hk3. useResize: `size` in dependency array causes frequent `onMouseDown` recreation

- **Files:** `hooks/useResize.ts`
- **Description:** `onMouseDown` captures `size` from closure and has it as a dependency. During drag, if `size` changes through other paths (e.g. `reset()` or programmatic set), `onMouseDown` is rebuilt. Using a ref for the initial capture value would be more stable.
