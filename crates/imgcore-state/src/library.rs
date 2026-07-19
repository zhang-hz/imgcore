use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileGroup;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileLibrary;
