use std::path::{Path, PathBuf};
use std::io::Write;
use tempfile::TempDir;

pub struct MockPlugin {
    pub dir: TempDir,
    pub manifest_path: PathBuf,
}

impl MockPlugin {
    pub fn create(name: &str) -> Self {
        let dir = TempDir::new().expect("temp dir for mock plugin");
        let manifest = serde_json::json!({
            "name": name, "version": "0.1.0", "author": "test",
            "description": "mock plugin", "abi_min": 1, "abi_max": 1, "provides": []
        });
        let manifest_path = dir.path().join("manifest.json");
        let mut f = std::fs::File::create(File::create(&manifest_path).unwrap()manifest_path).expect("create manifest file");
        f.write_all(&serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        Self { dir, manifest_path }
    }

    pub fn path(&self) -> &Path { self.dir.path() }
}
