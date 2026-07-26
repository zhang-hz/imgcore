use crate::StateResult;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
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
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileGroup {
    pub id: Uuid,
    pub name: String,
    pub file_ids: HashSet<Uuid>,
}

impl FileGroup {
    pub fn file_ids(&self) -> &HashSet<Uuid> {
        &self.file_ids
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileLibrary {
    entries: HashMap<Uuid, FileEntry>,
    groups: HashMap<Uuid, FileGroup>,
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
            tags: Vec::new(),
        };
        self.add_file(entry)
    }

    pub fn remove_file(&mut self, id: Uuid) {
        self.entries.remove(&id);
        for group in self.groups.values_mut() {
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

    pub fn create_group(&mut self, name: &str, file_ids: &[Uuid]) -> StateResult<Uuid> {
        let id = Uuid::new_v4();
        let group = FileGroup {
            id,
            name: name.to_string(),
            file_ids: file_ids.iter().cloned().collect(),
        };
        self.groups.insert(id, group);
        Ok(id)
    }

    pub fn delete_group(&mut self, id: Uuid) {
        self.groups.remove(&id);
    }
    pub fn group(&self, id: Uuid) -> Option<&FileGroup> {
        self.groups.get(&id)
    }
    pub fn groups(&self) -> Vec<&FileGroup> {
        self.groups.values().collect()
    }
}

#[allow(clippy::derivable_impls)]
impl Default for FileLibrary {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            groups: HashMap::new(),
        }
    }
}
