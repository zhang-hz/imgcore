use imgcore_state::{AppState, Persister};
use std::sync::Arc;
use tempfile::tempdir;

/// 并发保存不会把状态文件写坏（审计 F16/F17）：唯一 tmp 文件名 + 内部
/// 串行化，8 路并发 save 后 load 必须成功且结果为某次完整保存的快照，
/// 而不是交错写入的非法 JSON。
#[tokio::test]
async fn test_save_concurrent_no_corruption() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let persister = Arc::new(Persister::new(&path));

    let mut tasks = Vec::new();
    for i in 0..8u64 {
        let p = Arc::clone(&persister);
        tasks.push(tokio::spawn(async move {
            let mut state = AppState::new();
            state.settings.smart_debounce_ms = 100 + i;
            state.library.add_path("/tmp/f.jpg");
            p.save(&state).await.expect("concurrent save should succeed");
        }));
    }
    for t in tasks {
        t.await.unwrap();
    }

    // 最终文件必须是某次完整保存的结果（并发交错写会产出撕裂的非法 JSON）
    let loaded = persister.load().await.expect("state file must stay valid");
    assert!(
        (100..108).contains(&loaded.settings.smart_debounce_ms),
        "final state must come from one complete save, got {}",
        loaded.settings.smart_debounce_ms
    );

    // 唯一 tmp 文件在 rename 后不残留
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains("tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "no tmp file should remain after save, got {leftovers:?}"
    );
}

/// 目标路径被符号链接占用时，save 用 fs::rename 原子替换符号链接本身，
/// 不跟随写入受害者文件（审计 F23）；临时文件名不可预测也无法预置链接。
#[cfg(unix)]
#[tokio::test]
async fn test_save_replaces_symlink_target() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().unwrap();
    let victim = dir.path().join("victim.txt");
    std::fs::write(&victim, "victim-content").unwrap();
    let path = dir.path().join("state.json");
    symlink(&victim, &path).unwrap();

    let persister = Persister::new(&path);
    let mut state = AppState::new();
    state.settings.thumbnail_cache_mb = 321;
    persister.save(&state).await.expect("save over symlink");

    // 受害者文件内容未被篡改；目标路径已是常规文件而非符号链接
    assert_eq!(
        std::fs::read_to_string(&victim).unwrap(),
        "victim-content",
        "save must not follow the pre-set symlink"
    );
    assert!(
        !std::fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink(),
        "target must be replaced by a regular file"
    );
    let loaded = persister.load().await.unwrap();
    assert_eq!(loaded.settings.thumbnail_cache_mb, 321);
}
