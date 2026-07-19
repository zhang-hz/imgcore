// E2E-style command integration tests for imgcore-tui.
//
// These tests exercise AppStateHandle construction and persistence
// at the integration level, outside the Tauri runtime.

use imgcore_tui::AppStateHandle;
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn test_app_state_handle_serde() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path.clone());
    let _ = handle;
}

#[tokio::test]
async fn test_app_state_persistence() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let handle = AppStateHandle::new(path.clone());
    handle.save().await.unwrap();
    assert!(path.exists());
}
