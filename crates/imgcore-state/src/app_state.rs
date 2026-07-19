use serde::{Deserialize, Serialize};
/// Application-wide shared state (stub — will be expanded in a later task).
#[derive(Serialize, Deserialize, Serialize, Deserialize, Debug, Clone)]
pub struct AppState;
