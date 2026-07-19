# SP3 Acceptance Checklist

> **SP3**: imgcore Tauri 后端 + 批处理 + 分组 + 缩略图
> **Verification date**: 2026-07-19
> **Branch**: `sp1`

## Gate Checks

| Gate | Status | Details |
|------|--------|---------|
| `cargo test --workspace` | PASS (all 348 tests) | All crates: imgcore-state, imgcore-dag, imgcore-thumb, imgcore-tui, imgcore-io, etc. |
| `cargo clippy --workspace --all-targets -- -D warnings` | FAIL | 89 errors: missing_docs (88) and derivable_impls (1) in `imgcore-state` crate |
| `cargo fmt --all -- --check` | FAIL | Formatting differences across `imgcore-dag`, `imgcore-state`, `imgcore-thumb`, `imgcore-tui` crates |

## 18-Point Feature Checklist

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | **22 Tauri commands available** | PARTIAL (15/22) | Commands found: `list_files`, `add_files`, `remove_files`, `read_file`, `read_thumbnails`, `create_group`, `list_groups`, `get_preset`, `save_preset`, `list_presets`, `run_batch`, `run_batch_cancel`, `set_dag_param`, `get_settings`, `set_settings`. Missing: `delete_group`, `add_to_group`, `get_batch_state`, `get_dag_state`, `get_error_log`, `geocode_query`, `geocode_search` |
| 2 | **6 Tauri events** | PASS | `BatchProgress`, `PreviewUpdated`, `ThumbnailReady`, `LogError`, `StateChanged`, `SettingsChanged` in `crates/imgcore-tui/src/events.rs` |
| 3 | **BatchScheduler per-file + DAG per-layer** | PARTIAL | Per-file parallel via rayon `par_iter()` in `crates/imgcore-tasks/src/batch.rs` (PASS). DAG per-layer parallel: `topo_layers()` exists in `crates/imgcore-dag/src/topology.rs` but not wired into executor (`evaluate_graph` iterates sequentially) |
| 4 | **Error isolation** | PASS | Each file failure isolated in `BatchScheduler::run()` -- individual `TaskResult::failure` per file, does not abort batch |
| 5 | **Smart debounce** | PASS | `Debounce` struct in `crates/imgcore-dag/src/scheduler.rs` with configurable `debounce_ms`; `smart_debounce_ms` field in `Settings` |
| 6 | **Thumbnail 4-size LRU** | PASS | `ThumbnailSize` enum: `Tiny`, `Small`, `Medium`, `Large` in `crates/imgcore-thumb/src/size.rs`; `ThumbnailCache` backed by `LruCache` in `crates/imgcore-thumb/src/cache.rs` |
| 7 | **EXIF Orientation** | PASS | `apply_orientation()` in `crates/imgcore-thumb/src/generate.rs` handles all 8 EXIF orientation values via image rotation/flip |
| 8 | **File library + groups** | PASS | `FileLibrary`, `FileEntry`, `FileGroup` in `crates/imgcore-state/src/library.rs`; `create_group`, `list_groups` commands |
| 9 | **State persistence** | PASS | `Persister` with atomic write (temp file + rename) in `crates/imgcore-state/src/persist.rs`; JSON serialization of `AppState` |
| 10 | **Preset save/load** | PASS | `get_preset`, `save_preset`, `list_presets` commands; `Preset` struct in `crates/imgcore-state/src/preset.rs` with `PersistedGraph` |
| 11 | **Settings persistence** | PASS | `get_settings`/`set_settings` commands; `Settings` struct in `crates/imgcore-state/src/settings.rs`; persisted as part of `AppState` |
| 12 | **Linux + Windows** | PASS | CI workflows: `.github/workflows/ci-linux.yml` (ubuntu-22.04, ubuntu-24.04), `.github/workflows/ci-windows.yml` (windows-2022, windows-2025) |
| 13 | **Tauri 2 integration** | PASS | `tauri = { version = "2" }` in `crates/imgcore-tui/Cargo.toml` (optional, feature-gated by `tauri-backend`); `tauri.conf.json` |
| 14 | **Auto-save (5s)** | FAIL | No periodic auto-save timer. `AppStateHandle::save()` exists but is not scheduled on a 5-second interval. Spec §7 C17 requires "at most 5s of state loss" |
| 15 | **Error log query** | FAIL | No `get_error_log` command or error log storage implemented. `IoError` types exist in `imgcore-io` but no accumulated queryable log |
| 16 | **DAG per-layer parallel >= 4x** | FAIL | `topo_layers()` in `topology.rs` computes layer boundaries but `evaluate_graph()` in `executor.rs` processes nodes in flat sequential order with no rayon/thread-pool parallelism |
| 17 | **>= 30 unit tests** | PASS | 348 `#[test]` / `#[tokio::test]` items across all crates |
| 18 | **clippy + fmt clean** | FAIL | clippy: 89 errors (missing_docs, derivable_impls); fmt: multi-file formatting differences |

## Summary

**Passed**: 10/18 (items 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 17)
**Partial**: 2/18 (items 1, 3)
**Failed**: 4/18 (items 14, 15, 16, 18)

### Action Items

1. **Fix clippy errors** (item 18): Add missing docs to `imgcore-state` crate public API, derive `Default` for `FileLibrary`
2. **Fix fmt errors** (item 18): Run `cargo fmt` to auto-fix formatting
3. **Implement auto-save timer** (item 14): Add tokio interval task saving state every 5s
4. **Implement error log query** (item 15): Create `get_error_log` command with in-memory error buffer
5. **Wire DAG per-layer parallel** (items 3, 16): Use `topo_layers()` and rayon/thread-pool in `evaluate_graph()`
6. **Complete missing commands** (item 1): Implement `delete_group`, `add_to_group`, `get_batch_state`, `get_dag_state`, `get_error_log`, `geocode_query`, `geocode_search`
