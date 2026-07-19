#![allow(unused_imports, unused_variables, dead_code)]
use crate::{AppState, StateError, StateResult};
use serde::{Deserialize, Serialize};
use tokio::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct Persister {
    path: std::path::PathBuf,
}

impl Persister {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Atomic write: temp file + rename.
    pub async fn save(&self, state: &AppState) -> StateResult<()> {
        let json = serde_json::to_string_pretty(state)?;
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, json).await?;
        fs::rename(&tmp, &self.path).await?;
        Ok(())
    }

    pub async fn load(&self) -> StateResult<AppState> {
        let bytes = fs::read(&self.path).await?;
        let state: AppState = serde_json::from_slice(&bytes)?;
        if state.version != super::app_state::STATE_VERSION {
            return Err(StateError::VersionMismatch {
                expected: super::app_state::STATE_VERSION,
                found: state.version,
            });
        }
        Ok(state)
    }
}
