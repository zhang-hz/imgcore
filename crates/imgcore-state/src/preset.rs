use imgcore_dag::persistence::PersistedGraph;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: Uuid,
    pub name: String,
    pub graph: PersistedGraph,
    /// 审计 F09/F11：旧持久化文件无 metadata 字段（早期版本仅存
    /// id/name/graph），缺省反序列化失败——加 serde(default) 兼容旧数据，
    /// 缺失时回落 PresetMetadata::default()。
    #[serde(default)]
    pub metadata: PresetMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetMetadata {
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon_path: Option<PathBuf>,
}

impl Default for PresetMetadata {
    fn default() -> Self {
        Self {
            created_at: 0,
            updated_at: 0,
            description: String::new(),
            icon_path: None,
        }
    }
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
