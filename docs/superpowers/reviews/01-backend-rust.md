# Backend Rust Review

**Scope:** `crates/imgcore-tui/`, `crates/imgcore-dag/`, `crates/imgcore-state/`

---

## Severity: Critical

### C1. `AppStateHandle::Clone` creates independent subsystems, breaking shared state

- **Files:** `crates/imgcore-tui/src/state.rs:58-72`
- **Description:** `Clone` on `AppStateHandle` produces a completely independent `BatchScheduler`, `ProgressChannel`, and `ThumbnailGenerator`. If cloning occurs during Tauri command parsing or state wrapper copying (a common pattern for `Arc`-wrapped types), batch operations started through one handle are invisible to status queries through another. The `Clone` implementation defeats the shared-reference semantics that the `Arc` wrapper is meant to provide. `BatchScheduler::new()` is called again at line 66, creating a scheduler unrelated to the original instead of sharing a reference to the same scheduler.
- **Root cause:** `AppStateHandle` contains all fields as concrete types (`BatchScheduler`, `ProgressChannel`) rather than `Arc`. On clone they are rebuilt from scratch instead of reference-count-incremented.

### C2. `pipeline_save` writes to memory only -- data loss on crash

- **Files:** `crates/imgcore-tui/src/commands/pipeline.rs:48-72`
- **Description:** Presets are pushed into `state.presets`, but `wrapper.0.save().await` is never called. Within an approximately 1ms window, all saved presets are lost. This applies equally to all other state-mutating commands (`files_add`, `pipeline_add_node`, `settings_set`, etc.).
- **Failure scenario:** User configures pipeline, saves preset, app crashes or is killed. On restart, no presets exist.

### C3. No mutation command triggers persistence -- all modifications are volatile

- **Files:** All `crates/imgcore-tui/src/commands/*.rs` (`pipeline.rs:40,70,212`, `files.rs:37-38`, `groups.rs:22-23`, etc.)
- **Description:** Despite a fully functional `save()` method on `AppStateHandle` (lines 46-49), no Tauri command calls it. Every user action (add file, connect node, edit setting) is lost. Either persistence should trigger after each mutation command, or a throttled auto-save loop should be provided -- currently neither exists.
- **Failure scenario:** Any user workflow involving saving state: app restart loses everything.

### C4. `PersistedGraph.format_version` stored but never checked on deserialization

- **Files:** `crates/imgcore-dag/src/persistence.rs:13-14`
- **Description:** The `format_version` field exists for forward/backward compatibility but is never validated. `Persister::load()` checks `AppState` version (`crates/imgcore-state/src/persist.rs:27-32`) but never checks the graph version. If the format changes, old data silently deserializes, potentially corrupting.
- **Failure scenario:** Schema migration in a future version loads data from an incompatible format without detection.

### C5. `PersistedEdge` `Default` impl is semantically dangerous -- all-zero edge

- **Files:** `crates/imgcore-dag/src/persistence.rs:52-62`
- **Description:** `Default` produces an `id: Uuid::new_v4()` but `src: 0`, `dst: 0`, `src_port: 0`, `dst_port: 0`. If any code path accidentally uses `PersistedEdge::default()` (e.g. in `unwrap_or_default`), it creates an edge connecting node 0 port 0 to node 0 port 0. Using `Default` to mean "an empty/no-op instance" is misleading when all numeric fields are zero (a phantom node).
- **Failure scenario:** `unwrap_or_default()` on a failed edge parse creates an invisible edge to/from node 0.

---

## Severity: High

### H1. `pipeline_execute` is a complete stub -- no images processed

- **Files:** `crates/imgcore-tui/src/commands/pipeline.rs:379-411`
- **Evidence:** Line 392: `let _graph = graph_snapshot.ok_or_else(...)?;` -- variable starts with underscore, value immediately discarded. Lines 400-407: `tokio::spawn` just sleeps 100ms and emits a fake "ok" event. DAG executor, decoder, or any image processing code is never invoked.

### H2. `operators_schema` returns schemas for operators not in `all_operators()` list

- **Files:** `crates/imgcore-tui/src/commands/operators/mod.rs:90-94` vs `crates/imgcore-tui/src/commands/operators/operators_data.rs:16-173`
- **Description:** `all_operators()` lists 14 operators (`builtin:raw_input`, `builtin:transform`, `builtin:colorspace`, etc.). `operators_schema()` has schemas for `builtin:exposure` and `builtin:tone_curve` -- neither is in `all_operators()`. The frontend can list 14 operators but get schema data for none of them; it can get schema data for 2 operators never listed.
- **Failure scenario:** Frontend calls `operators.list` → 14 operators. Calls `operators.schema` for any of them → returns null/error.

### H3. Node ID type inconsistency: persistence uses u64, events use Uuid, PreviewUpdated uses Uuid

- **Files:** `persistence.rs:25` (`PersistedNode.id: u64`) vs `events.rs:27` (`PreviewUpdated.node_id: Uuid`) vs `pipeline.rs:92` (`NodeResponse.id: u64`)
- **Description:** If the event system tries to signal changes about nodes in the persistence model, it must use `u64`, but `AppEvent::PreviewUpdated` expects `Uuid`. This type break makes any event-driven state synchronization error-prone or impossible.

### H4. Node position key inconsistency: `pipeline_add_node` uses `"_position"` object, `pipeline_duplicate_node` uses `"_position_x"`/`"_position_y"` flat keys

- **Files:** `pipeline.rs:118` (`"_position": {"x": ..., "y": ...}`) vs `pipeline.rs:363-364` (`"_position_x"`, `"_position_y"`)
- **Description:** Duplicating a node creates it with a different parameter structure than adding a node. Any code that relies on position rendering will fail for duplicated nodes.

### H5. `pipeline_add_node` does not validate `op_id` -- any string accepted

- **Files:** `pipeline.rs:105-127`
- **Description:** No check that the provided `op_id` exists in `operators_list`. The frontend (or malicious caller) can add nodes with non-existent operators. This only fails at execution time (also broken) or never.

### H6. `batch_retry` is a no-op stub

- **Files:** `crates/imgcore-tui/src/commands/batch.rs:171-178`
- **Evidence:** `let _ = (batch_id, file_ids, wrapper); Ok(())` -- all parameters are discarded.

### H7. `files_histogram` is a stub -- always returns zero 256-bin histogram

- **Files:** `crates/imgcore-tui/src/commands/files.rs:201-218`
- **Evidence:** Lines 205-209: path is read then discarded (`let _path = {...}`). Instead, four zero-vectors are returned unconditionally.

### H8. `pipeline_logs` is a stub -- always returns empty vector

- **Files:** `pipeline.rs:524-530`
- **Evidence:** `let _ = max_count; Ok(vec![])`.

### H9. `system_diagnostics` and `system_info` return hardcoded zeroes

- **Files:** `crates/imgcore-tui/src/commands/system.rs:27-53`
- **Evidence:** All memory metrics are zero, cache hit rate is 0.0, active tasks is zero, `dag_nodes` and `dag_edges` are zero even with a loaded graph.

---

## Severity: Medium

### M1. Coarse-grained `RwLock<AppState>` -- contention during long operations

- **Files:** `state.rs:14`
- **Description:** A single `RwLock<AppState>` guards the entire application state. Long operations holding the read lock (e.g. `files_thumbnails` calling `get_or_generate` sequentially for each file, lines 105-112) block all writers. Since `ThumbnailGenerator` needs state access, this can produce measurable latency.

### M2. No `From<StateError>` or `From<DagError>` impl for `ApiError`

- **Files:** `crates/imgcore-tui/src/error.rs:1-24`
- **Description:** Every command must manually map internal errors to `ApiError` (e.g. `pipeline.rs:39,55,75`). This encourages `.map_err(|e| api_err!("string_code", e.to_string()))`, losing structured error detail.

### M3. Error codes are untyped strings without an enum

- **Files:** `error.rs:4-8`
- **Description:** Codes like `"invalid_graph"`, `"no_active_pipeline"` are written as plain strings. The frontend cannot enumerate/autocomplete them, and there is no compiler check for typos (e.g. `"serialize_error"` vs `"serialize_error "`).

### M4. `AppStateHandle` exposes all fields as `pub` -- no encapsulation

- **Files:** `state.rs:13-22`
- **Description:** Command code interacts with internals directly (`wrapper.0.registry.read(...)`, `wrapper.0.batch_scheduler.cancel()`) rather than through methods. There is no boundary to intercept access for auditing or logging.

### M5. `files_open_dialog` and `system_geocode` implemented as error returns

- **Files:** `files.rs:268`; `system.rs:68`
- **Description:** These are registered, fully-functional Tauri commands -- the frontend sees them as available API endpoints. If called, they just return an error.

### M6. `state_path` is relative to cwd -- unreliable in packaged Tauri app

- **Files:** `main.rs:16`
- **Description:** `PathBuf::from("imgcore-state.json")` resolves to the process working directory, which differs between dev and packaged/distribution builds. State files may be lost or placed in unexpected locations on update.

### M7. Operator data is hardcoded with emoji icons embedded in binary

- **Files:** `operators_data.rs:1-173`
- **Description:** No runtime registration, dynamic loading, or plugin system. If Unicode version or terminal/font support changes, emoji characters may not render correctly.

### M8. `settings_set` accepts arbitrary `Settings` values without validation

- **Files:** `settings.rs:14-20`
- **Description:** Ranges (e.g. `default_jxl_effort: i64` with no upper bound; `smart_debounce_ms: u64` with no upper bound) or enum values (`raw_engine` can be set to anything beyond `LibrawRs`/`LibRaw`) are not validated before writing.

### M9. `pipeline_duplicate_node` clones operator without validating against `operators_schema`

- **Files:** `pipeline.rs:346-375`
- **Description:** No check that `source.op_id` is a valid operator type. It just clones the `PersistedNode` directly.

### M10. `AppEvent::StateChanged` uses untyped strings

- **Files:** `events.rs:43-44`
- **Description:** `state_kind: String` can be any value. No enum constrains possible state kinds, making frontend matching fragile.

### M11. `PersistedNode` lacks dedicated `name`/`label` field

- **Files:** `persistence.rs:22-30`
- **Description:** Nodes have no label field. `pipeline_rename_node` must stuff the label into `params` as a special magic key.

---

## Severity: Low

### L1. `"_label"`, `"_enabled"`, `"_position"` keys smuggled through params field

- **Files:** `pipeline.rs:118,161,187`
- **Description:** Metadata (position, label, enabled/disabled) is mixed with actual operator params in the same JSON `Value` map. The underscore-prefix convention for filtering (lines 276, 302) is invisible outside documentation and may collide with user-supplied parameter names.

### L2. `AppEvent::PreviewUpdated` contains `node_id: Uuid` but DAG nodes use `u64`

- **Files:** `events.rs:27` vs `persistence.rs:25`
- **Description:** Code emitting the event cannot easily map the graph node ID to the event payload since types are incompatible.

### L3. Many mutation commands do not emit events

- **Files:** `files.rs:15-53`; `groups.rs:1-98`; `pipeline.rs:104-194`
- **Description:** No `AppEvent::StateChanged` or `AppEvent::SettingsChanged` emitted. The frontend must poll or guess when to re-read.

### L4. `pipeline_connect_nodes` parses `source_port: String` into `u8` instead of accepting `u8` directly

- **Files:** `pipeline.rs:209-215`
- **Description:** Unnecessary parsing through a string adds an extra error path if a non-numeric string is provided. Ports are numeric values and should be a numeric parameter.

### L5. `pipeline_set_graph` returns random UUID unrelated to graph

- **Files:** `pipeline.rs:42`
- **Description:** Return value `Uuid::new_v4()` does not identify any resource. A consumer cannot inspect it or use it for subsequent calls.

### L6. `pipeline_save` stores `now` timestamp on state but `updated_at` is never updated on load

- **Files:** `pipeline.rs:56,63`
- **Description:** If the same preset is saved twice, `updated_at` correctly sets to current time, but if loading an old preset JSON from disk, the `updated_at` field reflects the original save time rather than the load time.

### L7. `FileEntry.size: 0` and `FileEntry.mtime` is current time in `files_add` -- not real file metadata

- **Files:** `files.rs:28-36`
- **Description:** Adding a file with a path puts `size: 0` into state instead of reading actual file metadata.

### L8. `batch_status` returns static `"idle"` without polling scheduler

- **Files:** `batch.rs:144,156`
- **Description:** `state` is always hardcoded to `"idle"` regardless of actual `batch_scheduler` state.
