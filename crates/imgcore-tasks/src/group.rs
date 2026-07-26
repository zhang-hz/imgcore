use imgcore_state::FileGroup;
use std::collections::HashMap;
use uuid::Uuid;

pub struct GroupManager {
    groups: HashMap<Uuid, FileGroup>,
}

impl GroupManager {
    pub fn new() -> Self {
        Self {
            groups: HashMap::new(),
        }
    }
    pub fn create(&mut self, name: &str, file_ids: Vec<Uuid>) -> Uuid {
        let id = Uuid::new_v4();
        let group = FileGroup {
            id,
            name: name.to_string(),
            file_ids: file_ids.into_iter().collect(),
            color: None,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64,
        };
        self.groups.insert(id, group);
        id
    }
    pub fn get(&self, id: Uuid) -> Option<&FileGroup> {
        self.groups.get(&id)
    }
    pub fn list(&self) -> Vec<&FileGroup> {
        self.groups.values().collect()
    }
    pub fn delete(&mut self, id: Uuid) {
        self.groups.remove(&id);
    }
}

impl Default for GroupManager {
    fn default() -> Self {
        Self::new()
    }
}
