#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_dag::persistence::PersistedGraph;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: Uuid,
    pub name: String,
    pub graph: PersistedGraph,
    pub metadata: PresetMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetMetadata {
    pub created_at: i64,
    pub updated_at: i64,
    pub description: String,
    pub icon_path: Option<PathBuf>,
}

impl Preset {
    pub fn new(name: &str, graph: PersistedGraph) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: Uuid::new_v4(),
            name: name.to_string(),
            graph,
            metadata: PresetMetadata {
                created_at: now,
                updated_at: now,
                description: String::new(),
                icon_path: None,
            },
        }
    }
}
