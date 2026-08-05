//! P0-B 导入双写链路回归测试。
//!
//! 覆盖审计发现：
//! - F14 files_add 无存在性校验/规范化/去重，制造幻影条目（size=0/mtime=now）
//! - F14 files_select 每次点选都全量写盘 state JSON
//! - F14 files_remove 不清理 active_file_id，持久化悬垂引用
//! - F09/F05 files_open_dialog 返回新增条目 id 列表（前端不得回灌 files_add）
//!
//! 测试直接驱动与 tauri::State 解耦的核心逻辑（add_paths_to_library /
//! select_file / remove_files），不依赖完整 Tauri 运行时。

#![cfg(feature = "tauri-backend")]

use imgcore_tui::commands::files::{add_paths_to_library, prepare_path, remove_files, select_file};
use imgcore_tui::AppStateHandle;
use std::sync::Arc;
use tempfile::tempdir;
use uuid::Uuid;

/// 构造测试用 AppStateWrapper（临时目录保证 state.json 落盘路径合法）。
fn test_wrapper() -> (imgcore_tui::AppStateWrapper, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path);
    (imgcore_tui::AppStateWrapper(Arc::new(handle)), dir)
}

fn library_len(wrapper: &imgcore_tui::AppStateWrapper) -> usize {
    wrapper.0.state.read().library.files().len()
}

/// 在临时目录创建真实文件，返回其路径（canonical）。
fn make_real_file(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let p = dir.path().join(name);
    std::fs::write(&p, bytes).unwrap();
    p.canonicalize().unwrap()
}

/// F14：files_add 对不存在的路径返回明确错误，且不产生任何幻影条目。
#[test]
fn files_add_rejects_missing_path() {
    let (wrapper, _dir) = test_wrapper();
    let err = add_paths_to_library(&wrapper, &["/definitely/not/exists.jpg".to_string()])
        .expect_err("missing path must fail");
    assert_eq!(err.code, "file_not_found", "unexpected error code: {err:?}");
    assert_eq!(library_len(&wrapper), 0, "failed add must not mutate library");
}

/// F14：files_add 对目录路径返回明确错误。
#[test]
fn files_add_rejects_directory() {
    let (wrapper, dir) = test_wrapper();
    let dir_str = dir.path().display().to_string();
    let err = add_paths_to_library(&wrapper, &[dir_str]).expect_err("directory must fail");
    assert_eq!(err.code, "file_not_found");
    assert_eq!(library_len(&wrapper), 0);
}

/// F14：size/mtime 来自 fs::metadata 真实值（不再是 size=0/mtime=now 幻影），
/// 存储路径为 canonicalize 后的绝对路径。
#[test]
fn files_add_uses_real_metadata_and_canonical_path() {
    let (wrapper, dir) = test_wrapper();
    let real = make_real_file(&dir, "photo.jpg", b"1234567890");
    let entries = add_paths_to_library(&wrapper, &[real.display().to_string()]).unwrap();
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry.size, 10, "size must come from fs::metadata");
    assert_eq!(entry.path, real, "stored path must be canonical");
    // 写文件后立刻添加，mtime 应为写入时间附近（而非默认 0）
    assert!(entry.mtime > 0, "mtime must be a real timestamp");
    assert!(entry.mtime <= chrono::Utc::now().timestamp());
}

/// F14：同路径重复添加幂等——返回既有条目（相同 id），库中只保留一条。
/// 覆盖相对/绝对及符号链接写法：canonicalize 后统一去重。
#[test]
fn files_add_dedups_by_canonical_path() {
    let (wrapper, dir) = test_wrapper();
    let real = make_real_file(&dir, "dup.jpg", b"x");
    let first = add_paths_to_library(&wrapper, &[real.display().to_string()]).unwrap();
    // 同路径再次添加 → 返回既有条目
    let second = add_paths_to_library(&wrapper, &[real.display().to_string()]).unwrap();
    assert_eq!(first[0].id, second[0].id, "same path must return existing entry");
    assert_eq!(library_len(&wrapper), 1);
    // 符号链接指向同一文件 → canonicalize 后同样命中既有条目
    let link = dir.path().join("dup-link.jpg");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let third = add_paths_to_library(&wrapper, &[link.display().to_string()]).unwrap();
    assert_eq!(first[0].id, third[0].id, "symlink to same file must dedup");
    assert_eq!(library_len(&wrapper), 1);
    // 不同文件 → 正常新增
    let other = make_real_file(&dir, "other.jpg", b"y");
    let fourth = add_paths_to_library(&wrapper, &[other.display().to_string()]).unwrap();
    assert_ne!(first[0].id, fourth[0].id);
    assert_eq!(library_len(&wrapper), 2);
}

/// F14：批量添加中任一路径无效 → 整体失败，不产生部分写入。
#[test]
fn files_add_fails_atomically_on_any_invalid_path() {
    let (wrapper, dir) = test_wrapper();
    let real = make_real_file(&dir, "ok.jpg", b"a");
    let paths = vec![
        real.display().to_string(),
        "/definitely/not/exists.jpg".to_string(),
    ];
    let err = add_paths_to_library(&wrapper, &paths).expect_err("one bad path fails all");
    assert_eq!(err.code, "file_not_found");
    assert_eq!(library_len(&wrapper), 0, "no partial write on failure");
}

/// F14：files_select 仅在 active_file_id 实际变化时返回 changed=true。
/// （files_select 命令据此决定是否 save——不再每次点选都全量写盘。）
#[test]
fn select_file_changed_only_on_real_change() {
    let (wrapper, _dir) = test_wrapper();
    let id_a = Uuid::new_v4();
    let id_b = Uuid::new_v4();
    {
        let mut state = wrapper.0.state.write();
        state.library.add_file(imgcore_state::FileEntry {
            id: id_a,
            path: "/tmp/a.jpg".into(),
            size: 1,
            mtime: 1,
            rating: None,
            color_label: None,
            tags: vec![],
        });
        state.library.add_file(imgcore_state::FileEntry {
            id: id_b,
            path: "/tmp/b.jpg".into(),
            size: 1,
            mtime: 1,
            rating: None,
            color_label: None,
            tags: vec![],
        });
    }
    assert_eq!(select_file(&wrapper, Some(id_a)).unwrap(), true, "first select changes");
    assert_eq!(select_file(&wrapper, Some(id_a)).unwrap(), false, "same id: no change");
    assert_eq!(select_file(&wrapper, Some(id_b)).unwrap(), true, "different id changes");
    assert_eq!(select_file(&wrapper, None).unwrap(), true, "clear changes");
    assert_eq!(select_file(&wrapper, None).unwrap(), false, "already cleared: no change");
    // 不存在的 id → 明确错误（B2 竞态修复路径）
    let err = select_file(&wrapper, Some(Uuid::new_v4())).expect_err("missing id must fail");
    assert_eq!(err.code, "file_not_found");
}

/// F14：files_remove 删除 active_file_id 所指文件时一并置 None，
/// 避免持久化悬垂引用；删除非活动文件不影响 active_file_id。
#[test]
fn remove_files_clears_dangling_active_file_id() {
    let (wrapper, _dir) = test_wrapper();
    let id_a = Uuid::new_v4();
    let id_b = Uuid::new_v4();
    {
        let mut state = wrapper.0.state.write();
        state.library.add_file(imgcore_state::FileEntry {
            id: id_a,
            path: "/tmp/a.jpg".into(),
            size: 1,
            mtime: 1,
            rating: None,
            color_label: None,
            tags: vec![],
        });
        state.library.add_file(imgcore_state::FileEntry {
            id: id_b,
            path: "/tmp/b.jpg".into(),
            size: 1,
            mtime: 1,
            rating: None,
            color_label: None,
            tags: vec![],
        });
    }
    select_file(&wrapper, Some(id_a)).unwrap();
    // 删除非活动文件 → active_file_id 保持不变
    remove_files(&wrapper, &[id_b]).unwrap();
    assert_eq!(wrapper.0.state.read().active_file_id, Some(id_a));
    // 删除活动文件 → active_file_id 置 None
    remove_files(&wrapper, &[id_a]).unwrap();
    assert_eq!(wrapper.0.state.read().active_file_id, None);
    // 空删除（文件已删）安全
    remove_files(&wrapper, &[id_a]).unwrap();
    assert_eq!(wrapper.0.state.read().active_file_id, None);
}

/// F09：prepare_path 幂等校验（存在 + canonicalize + is_file）——重复调用无副作用。
#[test]
fn prepare_path_is_idempotent() {
    let (_, dir) = test_wrapper();
    let real = make_real_file(&dir, "meta.jpg", b"abc");
    let (c1, m1) = prepare_path(&real).unwrap();
    let (c2, m2) = prepare_path(&real).unwrap();
    assert_eq!(c1, c2);
    assert_eq!(m1.len(), m2.len());
    assert_eq!(m1.len(), 3);
}
