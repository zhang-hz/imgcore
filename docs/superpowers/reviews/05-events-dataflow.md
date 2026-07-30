# Events & Data Flow Review

**Scope:** Event system (Rust `events.rs`, frontend `events.ts`), data flow patterns across `App.tsx` and stores

---

## Severity: High

### H1. `api.listen<AppEvent>` uses wrong type union -- camelCase consumer types vs snake_case backend payload

- **Files:** `frontend/src/api/events.ts:27`, `types/events.ts`
- **Description:** The event listener is typed as `api.listen<AppEvent>(...)` where `AppEvent` is a union of consumer-facing interfaces using **camelCase** field names:

  ```ts
  interface BatchProgressEvent extends AppEventBase {
    kind: 'batch_progress';
    progress: BatchProgress;  // nested under `progress`, camelCase fields
  }
  ```

  But the Rust backend serializes via `#[serde(rename_all = "snake_case")]` and sends **snake_case** flattened JSON matching the `*Payload` interfaces:

  ```ts
  interface BatchProgressPayload {
    kind: 'batch_progress';
    batch_id: string;   // snake_case, flat
    state: string;
    done: number;
  }
  ```

  `App.tsx:55-62` uses `as unknown as PayloadType` casts to bypass type checking -- confirming the base type is wrong. All 6 event kinds (`batch_progress`, `preview_updated`, `thumbnail_ready`, `log_error`, `state_changed`, `settings_changed`) are affected.

- **Failure scenario:** Every event handler accesses camelCase fields (`payload.nodeId`, `payload.imageId`) that are `undefined` at runtime because the backend sends snake_case (`node_id`, `image_id`).

### H2. ThumbnailReady: Rust sends `image_id: Uuid`, TypeScript expects `image_url: string`

- **Files:** Rust `events.rs:32-36` vs TypeScript `events.ts:82-87`
- **Description:**
  - Rust: `ThumbnailReady { file_id: Uuid, size: String, image_id: Uuid }`
  - TypeScript: `ThumbnailReadyPayload { file_id: string, size: 'tiny'|'small'|'medium'|'large', image_url: string }`
  - Store handler expects: `(payload: { file_id: string, size: string, image_url: string }) => void`

  Different field name (`image_id` vs `image_url`) and different type (`Uuid` vs `string URL`). The store handler receives `undefined` for `image_url`.
- **Failure scenario:** Every `thumbnail_ready` event: thumbnail cannot be displayed because the payload field name doesn't match what the store expects.

---

## Severity: Medium

### M1. `App.tsx` uses `as unknown as PayloadType` casts -- type system bypassed

- **Files:** `App.tsx:55-63`
- **Description:** The event dispatcher in `App.tsx` uses `as unknown as BatchProgressPayload` (and similar) to work around the type mismatch between `AppEvent` and `AppEventPayload`. These casts disable all type checking on event data. Instead, the listener should be typed as `api.listen<AppEventPayload>` and the casts removed.

---

## Severity: Low

### L1. BatchProgressEvent nests payload under `progress` key, but backend sends flat structure

- **Files:** `events.ts:16-19` vs `events.ts:60-72`
- **Description:** `BatchProgressEvent` wraps payload under `progress: BatchProgress` (nested), while the backend sends fields at the top level (flat, matching `BatchProgressPayload`). The `as unknown as` cast in `App.tsx` hides this structural mismatch.

### L2. StateChangedEvent uses `kindName: string` while StateChangedPayload uses `state_kind: string`

- **Files:** `events.ts:42-43` vs `events.ts:98`
- **Description:** Not a runtime bug because `App.tsx`'s `onStateChanged` handler ignores the payload (line 64), but it's another type system inconsistency: `StateChangedEvent.kindName` vs `StateChangedPayload.state_kind` (which matches Rust's `state_kind`).

---

## Data Flow Assessment

### Unidirectional flow is correct

```
User action → React component → Store action → API call (invoke)
                                                       ↓
React re-render ← Zustand state update ← Store handler ← Tauri event (listen)
```

- `App.tsx` event dispatcher routes by `kind` field (lines 28-47)
- Each store handler updates its Zustand store
- React components subscribe via selectors

### Cross-store sync is correct but limited

Identified cross-references:
- `usePipelineStore` → `useAppStore`: Sets dirty flag via `markDirty()`/`markClean()`
- `useFilmstripStore` → `useAppStore`: Reads `library` in `selectAll()`
- `useAppStore.onStateChanged()` → `loadFiles()`: Reloads files on state change

These are limited and justified. No issues.

### Event listener lifecycle is correct

- `events.ts` `setupEventListeners` has `if (unlisten) return` guard (line 25)
- `teardownEventListeners` calls `unlisten?.()` and nulls reference (lines 51-54)
- `App.tsx` calls `teardownEventListeners` in `useEffect` cleanup (lines 69-71)
- `useEffect` uses `[]` dependency array -- mount/unmount only once
- No listener leak

---

## Summary

| # | Severity | File | Issue |
|---|----------|------|-------|
| 1 | **High** | `events.ts:27` | `api.listen<AppEvent>` uses wrong type union; `AppEvent` (camelCase consumer types) incompatible with `AppEventPayload` (snake_case serde format) |
| 2 | **High** | `events.rs:33` ↔ `events.ts:83` | Rust `ThumbnailReady.image_id: Uuid` vs TS `image_url: string` -- different field name and type. Thumbnail handling broken. |
| 3 | **Medium** | `App.tsx:55-63` | `as unknown as PayloadType` cast pattern defeats type system. Fix: change listener type to `AppEventPayload`. |
| 4 | **Low** | `events.ts:16-19` vs `events.ts:60-72` | `BatchProgressEvent` nests `progress`, payload is flat. Worked around via casts. |
