#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_dag::persistence::PersistedGraph;
use imgcore_state::{AppState, Persister, Preset};
use tempfile::tempdir;

#[tokio::test]
async fn test_state_roundtrip() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("state.json");
    let persister = Persister::new(&path);

    let mut state = AppState::new();
    state
        .presets
        .push(Preset::new("test", PersistedGraph::default()));
    state.library.add_path("/tmp/a.jpg");

    persister.save(&state).await.unwrap();
    let loaded = persister.load().await.unwrap();
    assert_eq!(loaded.presets.len(), 1);
    assert_eq!(loaded.library.files().len(), 1);
}

#[test]
fn test_state_serde() {
    let state = AppState::new();
    let json = serde_json::to_string(&state).unwrap();
    let s2: AppState = serde_json::from_str(&json).unwrap();
    assert_eq!(state.version, s2.version);
}
