use crate::StateResult;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub id: Uuid,
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    #[serde(default)]
    pub rating: Option<i8>,
    #[serde(default)]
    pub color_label: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileGroup {
    pub id: Uuid,
    pub name: String,
    pub file_ids: HashSet<Uuid>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub created_at: i64,
}

impl FileGroup {
    pub fn file_ids(&self) -> &HashSet<Uuid> {
        &self.file_ids
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileLibrary {
    entries: HashMap<Uuid, FileEntry>,
    groups: Vec<FileGroup>,
}

impl FileLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_file(&mut self, entry: FileEntry) -> Uuid {
        let id = entry.id;
        self.entries.insert(id, entry);
        id
    }

    pub fn add_path(&mut self, path: &str) -> Uuid {
        let entry = FileEntry {
            id: Uuid::new_v4(),
            path: PathBuf::from(path),
            size: 0,
            mtime: Utc::now().timestamp(),
            rating: None,
            color_label: None,
            tags: Vec::new(),
        };
        self.add_file(entry)
    }

    pub fn remove_file(&mut self, id: Uuid) {
        self.entries.remove(&id);
        for group in self.groups.iter_mut() {
            group.file_ids.remove(&id);
        }
    }

    pub fn files(&self) -> Vec<&FileEntry> {
        self.entries.values().collect()
    }
    pub fn file(&self, id: Uuid) -> Option<&FileEntry> {
        self.entries.get(&id)
    }

    pub fn file_mut(&mut self, id: Uuid) -> Option<&mut FileEntry> {
        self.entries.get_mut(&id)
    }

    /// 按存储路径查找既有条目（files_add 幂等去重辅助：canonical 路径已存在
    /// 时返回既有条目，不再重复添加）。
    pub fn find_by_path(&self, path: &Path) -> Option<&FileEntry> {
        self.entries.values().find(|e| e.path == path)
    }

    pub fn create_group(
        &mut self,
        name: &str,
        file_ids: &[Uuid],
        color: Option<String>,
    ) -> StateResult<Uuid> {
        let id = Uuid::new_v4();
        let group = FileGroup {
            id,
            name: name.to_string(),
            file_ids: file_ids.iter().cloned().collect(),
            color,
            created_at: Utc::now().timestamp(),
        };
        self.groups.push(group);
        Ok(id)
    }

    pub fn delete_group(&mut self, id: Uuid) {
        self.groups.retain(|g| g.id != id);
    }
    pub fn group(&self, id: Uuid) -> Option<&FileGroup> {
        self.groups.iter().find(|g| g.id == id)
    }
    pub fn groups(&self) -> Vec<&FileGroup> {
        self.groups.iter().collect()
    }

    pub fn groups_mut(&mut self) -> &mut Vec<FileGroup> {
        &mut self.groups
    }
}

#[allow(clippy::derivable_impls)]
impl Default for FileLibrary {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            groups: Vec::new(),
        }
    }
}
