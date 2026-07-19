use uuid::Uuid;

/// A single file entry in the library (stub).
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub id: Uuid,
}

/// A group of related files (stub).
#[derive(Debug, Clone)]
pub struct FileGroup {
    pub id: Uuid,
}

/// The full file library (stub).
#[derive(Debug, Clone)]
pub struct FileLibrary;
