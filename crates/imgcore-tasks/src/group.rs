//! File-grouping logic.
//!
//! TODO: Full implementation in future sprints.

use uuid::Uuid;

/// A logical grouping of files (e.g. all variants of a single shot).
pub struct FileGroup {
    pub group_id: Uuid,
    pub file_ids: Vec<Uuid>,
}

/// Manages creation and lookup of [`FileGroup`]s.
pub struct GroupManager {
    groups: Vec<FileGroup>,
}

impl GroupManager {
    pub fn new() -> Self {
        Self { groups: Vec::new() }
    }

    /// Register a new group.
    pub fn add_group(&mut self, group: FileGroup) {
        self.groups.push(group);
    }
}
