#![allow(unused_imports, unused_variables, dead_code)]
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GpsProvider {
    #[default]
    None,
    Gaode,
    Baidu,
    Google,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RawEngine {
    LibrawRs,
    #[default]
    LibRaw,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub gps_provider: GpsProvider,
    pub gps_api_keys: HashMap<GpsProvider, String>,
    pub smart_debounce_ms: u64,
    pub thumbnail_cache_mb: u64,
    pub raw_engine: RawEngine,
    pub default_output_format: String,
    pub default_output_dir: Option<PathBuf>,
    pub default_jxl_effort: i64,
    pub default_jxl_distance: f64,
    pub default_avif_quality: i64,
    pub default_heif_quality: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gps_provider: GpsProvider::None,
            gps_api_keys: HashMap::new(),
            smart_debounce_ms: 100,
            thumbnail_cache_mb: 100,
            raw_engine: RawEngine::LibRaw,
            default_output_format: "jxl".to_string(),
            default_output_dir: None,
            default_jxl_effort: 7,
            default_jxl_distance: 1.0,
            default_avif_quality: 90,
            default_heif_quality: 90,
        }
    }
}
