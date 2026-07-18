use std::path::{Path, PathBuf};
use std::io::Write;
use tempfile::TempDir;

/// A mock plugin created in a temporary directory for testing.
///
/// Writes a `manifest.json` with the given name and default test values.
pub struct MockPlugin {
    /// Temporary directory containing the mock plugin files.
    pub dir: TempDir,
    /// Path to the generated `manifest.json`.
    pub manifest_path: PathBuf,
}

impl MockPlugin {
    /// Create a new mock plugin in a temp directory.
    pub fn create(name: &str) -> Self {
        let dir = TempDir::new().expect("temp dir for mock plugin");
        let manifest = serde_json::json!({
            "name": name, "version": "0.1.0", "author": "test",
            "description": "mock plugin", "abi_min": 1, "abi_max": 1, "provides": []
        });
        let manifest_path = dir.path().join("manifest.json");
        let bytes = serde_json::to_vec_pretty(&manifest).expect("serialize manifest");
        std::fs::write(&manifest_path, bytes).expect("write manifest");
        Self { dir, manifest_path }
    }

    /// Return the path to the temporary directory containing the mock plugin.
    pub fn path(&self) -> &Path { self.dir.path() }
}
