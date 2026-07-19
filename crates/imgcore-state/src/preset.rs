use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An editing preset (stub — will be expanded in a later task).
#[derive(Serialize, Deserialize, Serialize, Deserialize, Debug, Clone)]
pub struct Preset {
    pub id: Uuid,
}
