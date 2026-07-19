use imgcore_tui::AppStateHandle;
use std::path::PathBuf;
use tempfile::tempdir;

#[tokio::test]
async fn test_app_state_handle_creation() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path);
    handle.save().await.unwrap();
    handle.load().await.unwrap();
}
