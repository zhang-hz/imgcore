# Frontend Stores Review

**Scope:** 8 Zustand stores under `src/stores/`

---

## Severity: High

### H1. useSettingsStore: Type mismatch between AppSettings (camelCase) and Settings (snake_case)

- **Files:** `useSettingsStore.ts:39,49`; `api/settings.ts` vs `types/settings.ts`
- **Description:** `loadSettings` casts API response (type `Settings`, fields like `preview_cache_mb`, `worker_threads`) as `Partial<AppSettings>` (fields like `thumbnailCacheMb`, `rawEngine`). `saveSettings` does the reverse: casts `AppSettings` as `settings as unknown as Settings`. The two types are completely differently named and structured; the casts bypass all type safety -- data is silently corrupted on round-trip.
- **Failure scenario:** Backend sends `{ preview_cache_mb: 500 }`; `loadSettings` merges it into `thumbnailCacheMb` in `AppSettings` -- but the backend field has no corresponding property in `AppSettings`, so the value is silently dropped. The reverse: frontend saves `thumbnailCacheMb` cast to `Settings`, which the backend doesn't recognize.

### H2. useFilmstripStore: Object URL leak in loadThumbnails

- **Files:** `useFilmstripStore.ts:131`
- **Description:** `URL.createObjectURL(new Blob([images[i]]))` creates object URLs, but `URL.revokeObjectURL` is never called anywhere in the store. Every thumbnail reload leaks blob references until document unload or manual reclamation.
- **Failure scenario:** Scrolling through a large gallery triggers multiple `loadThumbnails` calls; accumulated unreleased blob URLs consume significant memory, eventually crashing the browser in long sessions.

### H3. usePipelineStore: V2 API operations missing dirty marking

- **Files:** `usePipelineStore.ts:210,215,234,242,251,268,273`
- **Description:** V2 operations (`addOpNode`, `renameNodeV2`, `duplicateNode`, `toggleNode`, `connectNodes`, `disconnectNodes`, `setNodeParams`) directly mutate local nodes/edges but never call `markDirty()`. V1 counterparts (`addNode`, `removeNode`, `setNodes`, etc.) all call `markDirty()` correctly. This means pipeline edits in V2 components never set `isDirty` to true, so dirty-dependent UI features ("unsaved changes" warning, auto-save) fail.
- **Failure scenario:** User inserts nodes, connects them, tweaks params in V2 UI; `isDirty` stays false; navigating away shows no confirmation dialog, changes silently lost.

### H4. usePipelineStore: saveGraph overwrites created_at every time

- **Files:** `usePipelineStore.ts:183`
- **Description:** `saveGraph` creates metadata as `{ created_at: Date.now(), modified_at: Date.now(), ... }`. Each save resets `created_at` to the current time. Should preserve original `created_at` (from loaded graph or first save) and only update `modified_at`.
- **Failure scenario:** After multiple saves, pipeline history shows `created_at` as "just now" rather than when the user originally created the pipeline.

### H5. useBatchStore: Duplicate queue entries for the same file in onBatchProgress

- **Files:** `useBatchStore.ts:380-391`
- **Description:** When `payload.current_file` is contained in state but not yet present in `s.queue`, `onBatchProgress` synthesizes a new `BatchItemStatus` entry keyed as `batch_${Date.now()}_${s.queue.length}`. If multiple progress events fire for the same file before the first causes a state update, each event creates a duplicate synthetic entry.
- **Failure scenario:** Backend sends two `onBatchProgress` events quickly for the same current file; resulting state has two entries pointing to the same `current_file`.

---

## Severity: Medium

### M1. useAppStore: selectFile sets selectedFileId to deselected file in multi-select mode

- **Files:** `useAppStore.ts:132-151`
- **Description:** When toggling selection in multi-select mode, `selectedFileId` is always set to `id`, even if the file was just removed from selection (`next.has(id)` → `next.delete(id)` → but still `selectedFileId: id`). This means `selectedFileId` may reference a file not actually selected.
- **Failure scenario:** User Ctrl+clicks to deselect a file; `selectedFileIds` removes the ID but `selectedFileId` still points to it. UI keying on `selectedFileId` shows a file that isn't selected.

### M2. useFilmstripStore: Thumbnail mapping assumes API response order matches request order

- **Files:** `useFilmstripStore.ts:129-131`
- **Description:** `ids.forEach((id, i) => entries.set(id, { ... image_url: URL.createObjectURL(new Blob([images[i]])) }))` assumes `images: ArrayBuffer[]` is in 1:1 order with input `ids: string[]`. Tauri's `invoke` maintains element ordering for the same JS array through JSON serialization, but `ArrayBuffer[]` is transferred as binary frames -- the backend doesn't guarantee order preservation in documentation. If the backend reorders responses, thumbnails map to wrong files.
- **Failure scenario:** Backend sends thumbnail buffers in different order than requested. ID `"file_B"` receives thumbnail meant for `"file_A"`. User sees wrong image for filename.

### M3. usePluginStore: filteredPlugins ignores selectedCategory

- **Files:** `usePluginStore.ts:54-69,87-91,119-123`
- **Description:** V1 `filteredOperators()` filters by searchQuery and selectedCategory. V2 `filteredPlugins` and `applyFilter` only filter by searchQuery. `selectedCategory` (V1) / `categoryDefs` (V2) do not affect filtered results. Category/tab selection UI in V2 components does not filter the plugin list.
- **Failure scenario:** User clicks a category tab → `selectedCategory` updated via `setSelectedCategory` → but `filteredPlugins` doesn't recompute → all plugins still shown, no category filtering.

### M4. useSettingsStore: Unsafe type casts on critical paths

- **Files:** `useSettingsStore.ts:39,49,63,68`
- **Description:** Four type casts (`settings as Partial<AppSettings>`, `settings as unknown as Settings`, `value as unknown`, `tab as SettingsState['activeTab']`) completely abandon TypeScript type safety. Any of these can silently pass but produce entirely wrong structures, causing runtime data corruption.
- **Failure scenario:** Developer renames a field in `AppSettings` but forgets to update `Settings` in `api/settings.ts` (or vice versa). No compile error; data silently lost on round-trip.

### M5. useOverrideStore: getOverrideStatus declares 'expression' but never returns it

- **Files:** `useOverrideStore.ts:134-141`
- **Description:** The return type is `'inherited' | 'override' | 'expression'`, but the function has only two code paths: returns `'override'` when found in the for-loop, `'inherited'` after loop ends. `'expression'` is never produced. This is a dead state value that no `switch`/`if` in any UI can observe. Either dead feature or missing logic in `getOverrideStatusV2`.

### M6. useToastStore: Auto-dismiss timer closure trap

- **Files:** `useToastStore.ts:45-49`
- **Description:** The timer callback captures the lexical scope `s` from outside the `set` parameter `(s) =>`. When multiple toasts dismiss at the same time, `s` is the snapshot state at initial render, not the latest state at timer fire time. If two toasts have the same duration, timer 1's `filter` may run before another toast's `setTimeout` -- but using `s` (lexical closure) may miss the second toast.
- **Suggested fix:** Use `set((state) => ({ toasts: state.toasts.filter(t => t.id !== id) }))` instead of capturing from closure.

### M7. useBatchStore: Possible ID collision in createJob/addToQueue

- **Files:** `useBatchStore.ts:92,149`
- **Description:** IDs are generated as `batch_${Date.now()}` with no randomness. Two calls within the same millisecond produce identical IDs. Zustand overwrites previous state.
- **Failure scenario:** User adds two jobs in rapid succession. Second overwrites first.

### M8. useOverrideStore: clearAllOverrides does not clear V2 overrides

- **Files:** `useOverrideStore.ts:70`
- **Description:** `clearAllOverrides` resets `s.images = {}` (V1 state) but does not clear `s.overrides` (V2's `Record<OverrideLevel, Record<string, Record<string, unknown>>>`). No `clearAllOverridesV2` method exists for V2.
- **Failure scenario:** "Reset all overrides" button as part of a V2 override editing workflow; it clears only half the state, leaving V2 panels showing residual overrides.

---

## Severity: Low

### L1. useAppStore: loadFiles does not refresh groups after file load

- **Files:** `useAppStore.ts:90-97`
- **Description:** `loadFiles` updates `files` and `library` but not `groups`. If the backend has added/removed group groupings between file list loads, the group list becomes stale until `loadGroups` is called explicitly.
- **Impact:** File group selector may show groups that no longer exist or miss new groups.

### L2. usePipelineStore: selectNode/selectEdge inconsistent with V1 setSelectedNode on markDirty

- **Files:** `usePipelineStore.ts:117` (`setSelectedNode` calls `markDirty()`) vs `316-317` (`selectNode`/`selectEdge` don't call)
- **Description:** V1 `setSelectedNode` marks dirty, while V2 `selectNode`/`selectEdge` do not. Node selection alone is semantically not a dirtying change, so V2 is correct. But V1's method incorrectly marks dirty, creating a subtle side effect: making a selection triggers "unsaved changes" prompt in V1 API but not V2.

### L3. useAppStore: addFiles does not deduplicate

- **Files:** `useAppStore.ts:65-66`
- **Description:** `addFiles` simply concatenates the array with no duplicate check. If the same file ID is added twice, it appears as duplicates in `files`/`library`.
- **Impact:** User opens same folder twice → duplicate file entries in grid/gallery.

### L4. usePipelineStore: copyNode's async signature defeats its synchronous API nature

- **Files:** `usePipelineStore.ts:226-232`
- **Description:** `copyNode` returns `Promise<PipelineNode | null>` but never sets any state locally -- it delegates to the backend API and returns the result. The caller must manage what to do with it. This can be problematic if a drag-and-drop system expects a synchronous return to revert the operation.

### L5. useBatchStore: clearCompleted accounting inconsistency for completedItems and failedItems

- **Files:** `useBatchStore.ts:220-231`
- **Description:** `clearCompleted` filters out items with status `'done'` or `'cancelled'`, sets `completedItems` to 0 (even if some successful items remain unfiltered), and recalculates `failedItems` from remaining failed items in the unfiltered array. Since `completedItems` is not recalculated from remaining completed items, it's zeroed out. This is only misreported after `clearCompleted` (a one-shot UI reset).

### L6. Cross-store V1/V2 state duplication

- **Scope:** All stores
- **Description:** Every store maintains duplicated V1 and V2 state that are supposed to stay in sync (`library`/`files`, `thumbnails`/`thumbnailEntries`, `selectedNodeId`/`selectedEdgeId`, etc.). This dual-state pattern is prone to divergence because: a) V2 operations update V2 state but not V1 legacy properties, or b) vice versa. The migration should phase out V1 properties but currently keeps both sets of data under different keys.
- **Note:** May not produce immediate errors if old V1 components are still in use, but increases maintenance burden.

### L7. usePipelineStore: markClean not called after loadGraph

- **Files:** `usePipelineStore.ts:165-175`
- **Description:** `loadGraph` (loading a saved graph from backend) does not clear dirty state via `markClean()`. After load, a fresh pipeline incorrectly appears dirty until manually saved -- even though no changes have been made.

### L8. usePipelineStore: markClean not called after saveGraph

- **Files:** `usePipelineStore.ts:178-189`
- **Description:** After successful save, `isDirty` should be set to false. Omission means user gets misleading "unsaved changes" prompt when trying to leave after saving.

---

## Summary

| Severity | Count | Key Files |
|----------|-------|-----------|
| High | 5 | useSettingsStore, useFilmstripStore, usePipelineStore (x2), useBatchStore |
| Medium | 8 | useAppStore, useFilmstripStore, usePluginStore, useSettingsStore, useOverrideStore (x2), useToastStore, useBatchStore |
| Low | 8 | Spread across all stores |
