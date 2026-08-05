//! F14 回归：groups 命令的文件/名称校验（纯逻辑部分）。
//!
//! 修复前 groups_create/groups_add_files 对 file_ids 不做存在性校验、
//! 对 name 不做非空校验——任意 UUID/空串都被接受并持久化。
//! 校验辅助函数（group_name_error / missing_file_ids）在此锁定契约；
//! 命令薄层（tauri::State 上下文）由 E2E 覆盖。

#![cfg(feature = "tauri-backend")]

use imgcore_state::{FileEntry, FileLibrary};
use imgcore_tui::commands::groups::{group_name_error, missing_file_ids};
use uuid::Uuid;

fn library_with(ids: &[Uuid]) -> FileLibrary {
    let mut lib = FileLibrary::new();
    for id in ids {
        lib.add_file(FileEntry {
            id: *id,
            path: format!("/photos/{id}.jpg").into(),
            size: 100,
            mtime: 1,
            rating: None,
            color_label: None,
            tags: vec![],
        });
    }
    lib
}

/// F14：空串/纯空白组名必须拒绝。
#[test]
fn group_name_error_rejects_blank_names() {
    for bad in ["", "   ", "\t", "\n"] {
        assert!(
            group_name_error(bad).is_some(),
            "name={bad:?} 应被拒绝"
        );
    }
    // 前后空白但内容非空 → 合法（trim 后非空）
    assert!(group_name_error("  旅行  ").is_none());
    assert!(group_name_error("旅行").is_none());
}

/// F14：不存在的 file_id 必须被检出（存在与不存在的混合列表只报缺失项）。
#[test]
fn missing_file_ids_reports_only_absent() {
    let existing = [Uuid::new_v4(), Uuid::new_v4()];
    let lib = library_with(&existing);
    let ghost_a = Uuid::new_v4();
    let ghost_b = Uuid::new_v4();

    // 全部存在 → 空
    assert!(missing_file_ids(&lib, &existing).is_empty());
    // 空列表 → 空
    assert!(missing_file_ids(&lib, &[]).is_empty());
    // 混合 → 只报缺失
    let mut mixed = vec![existing[0], ghost_a, existing[1], ghost_b];
    let mut missing = missing_file_ids(&lib, &mixed);
    missing.sort();
    mixed.sort_by_key(|u| u.to_string());
    assert_eq!(missing, [ghost_a, ghost_b]);
}

/// F14：不存在任何文件的空库中，任何 id 都算缺失。
#[test]
fn missing_file_ids_in_empty_library() {
    let lib = FileLibrary::new();
    let id = Uuid::new_v4();
    assert_eq!(missing_file_ids(&lib, &[id]), [id]);
}
