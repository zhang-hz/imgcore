use imgcore_state::{FileEntry, GpsProvider, StateError};
use imgcore_tui::AppStateHandle;
use tempfile::tempdir;
use uuid::Uuid;

#[tokio::test]
async fn test_app_state_handle_creation() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path);
    handle.save().await.unwrap();
    handle.load().await.unwrap();
}

/// 回归测试（审计 F16/F23/F32 — 持久化只写不读）：模拟"启动接线 load() 后重启"。
/// 第一个句柄写入图库/设置并保存，第二个句柄（新进程等价物）load() 后必须恢复。
#[tokio::test]
async fn test_restart_restores_persisted_state() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");

    // "第一次运行"：写入状态并 save()
    let handle1 = AppStateHandle::new(path.clone());
    let file_id = Uuid::new_v4();
    {
        let mut state = handle1.state.write();
        state.library.add_file(FileEntry {
            id: file_id,
            path: "/photos/test.jpg".into(),
            size: 12345,
            mtime: 1700000000,
            rating: Some(5),
            color_label: Some("blue".into()),
            tags: vec!["trip".into()],
        });
        state
            .settings
            .gps_api_keys
            .insert(GpsProvider::Google, "fake-key".into());
    }
    handle1.save().await.expect("save should succeed");

    // "重启"：同一路径新建句柄（main.rs 启动即调用 load()）
    let handle2 = AppStateHandle::new(path.clone());
    handle2.load().await.expect("load should succeed");
    {
        let state = handle2.state.read();
        let restored = state.library.file(file_id).expect("file restored after restart");
        assert_eq!(restored.path.to_str().unwrap(), "/photos/test.jpg");
        assert_eq!(restored.rating, Some(5));
        assert_eq!(restored.color_label.as_deref(), Some("blue"));
        assert_eq!(state.settings.gps_api_keys.len(), 1);
    }
}

/// load() 对不存在的状态文件返回 NotFound（main.rs 首次运行以此为正常路径，
/// 记录 info 后以空状态继续，而不是启动失败或写坏磁盘）。
#[tokio::test]
async fn test_load_missing_file_is_not_found() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("never-existed.json");
    let handle = AppStateHandle::new(path);
    let err = handle.load().await.unwrap_err();
    assert!(
        matches!(err, StateError::Io(_)),
        "missing file must surface as StateError::Io, got {err:?}"
    );
}

/// 版本不匹配的旧文件 load 时返回 VersionMismatch 而不是静默接受。
#[tokio::test]
async fn test_load_version_mismatch() {
    use imgcore_state::Persister;
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    // 用真实 AppState 序列化再篡改 version，保证其余字段完整可反序列化。
    let mut bogus = imgcore_state::AppState::new();
    bogus.version = 999;
    let json = serde_json::to_string_pretty(&bogus).unwrap();
    std::fs::write(&path, json).unwrap();
    let persister = Persister::new(&path);
    let err = persister.load().await.unwrap_err();
    assert!(
        matches!(err, StateError::VersionMismatch { .. }),
        "version mismatch must surface as StateError::VersionMismatch, got {err:?}"
    );
}
