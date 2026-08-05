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
    // === New fields (v2 API) — Option<T> for backward compatibility
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub preview_cache_mb: Option<u64>,
    #[serde(default)]
    pub auto_clear_cache: Option<bool>,
    #[serde(default)]
    pub worker_threads: Option<u32>,
    #[serde(default)]
    pub gpu_acceleration: Option<bool>,
    #[serde(default)]
    pub default_jpeg_quality: Option<i64>,
    #[serde(default)]
    pub plugin_directory: Option<String>,
    #[serde(default)]
    pub log_level: Option<String>,
    #[serde(default)]
    pub max_log_size_mb: Option<u64>,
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
            theme: None,
            language: None,
            preview_cache_mb: None,
            auto_clear_cache: None,
            worker_threads: None,
            gpu_acceleration: None,
            default_jpeg_quality: None,
            plugin_directory: None,
            log_level: None,
            max_log_size_mb: None,
        }
    }
}

/// `settings_set` 的合并载荷（审计 F15）：每个字段都是 Option，仅覆盖
/// 载荷中出现的字段；未出现或为 null 的字段落到 `None` = "未提供"，
/// 合并时保留现值——前端每次保存不再把 gps_api_keys / 输出格式 / v2
/// 配置等未管理字段清零。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettingsPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gps_provider: Option<GpsProvider>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gps_api_keys: Option<HashMap<GpsProvider, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_debounce_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_cache_mb: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_engine: Option<RawEngine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_output_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_output_dir: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_jxl_effort: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_jxl_distance: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_avif_quality: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_heif_quality: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_cache_mb: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_clear_cache: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_threads: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_acceleration: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_jpeg_quality: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_directory: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_log_size_mb: Option<u64>,
}

impl Settings {
    /// 合并写入（审计 F15）：仅覆盖载荷中出现的字段，未出现/为 null 的
    /// 字段保留现值；与 serde Option 语义协调（absent 与 null 都落到
    /// `None` = "未提供"）。
    pub fn merge(&mut self, patch: &SettingsPatch) {
        if let Some(v) = patch.gps_provider {
            self.gps_provider = v;
        }
        if let Some(v) = &patch.gps_api_keys {
            self.gps_api_keys = v.clone();
        }
        if let Some(v) = patch.smart_debounce_ms {
            self.smart_debounce_ms = v;
        }
        if let Some(v) = patch.thumbnail_cache_mb {
            self.thumbnail_cache_mb = v;
        }
        if let Some(v) = patch.raw_engine {
            self.raw_engine = v;
        }
        if let Some(v) = &patch.default_output_format {
            self.default_output_format = v.clone();
        }
        if let Some(v) = &patch.default_output_dir {
            self.default_output_dir = Some(v.clone());
        }
        if let Some(v) = patch.default_jxl_effort {
            self.default_jxl_effort = v;
        }
        if let Some(v) = patch.default_jxl_distance {
            self.default_jxl_distance = v;
        }
        if let Some(v) = patch.default_avif_quality {
            self.default_avif_quality = v;
        }
        if let Some(v) = patch.default_heif_quality {
            self.default_heif_quality = v;
        }
        if let Some(v) = &patch.theme {
            self.theme = Some(v.clone());
        }
        if let Some(v) = &patch.language {
            self.language = Some(v.clone());
        }
        if let Some(v) = patch.preview_cache_mb {
            self.preview_cache_mb = Some(v);
        }
        if let Some(v) = patch.auto_clear_cache {
            self.auto_clear_cache = Some(v);
        }
        if let Some(v) = patch.worker_threads {
            self.worker_threads = Some(v);
        }
        if let Some(v) = patch.gpu_acceleration {
            self.gpu_acceleration = Some(v);
        }
        if let Some(v) = patch.default_jpeg_quality {
            self.default_jpeg_quality = Some(v);
        }
        if let Some(v) = &patch.plugin_directory {
            self.plugin_directory = Some(v.clone());
        }
        if let Some(v) = &patch.log_level {
            self.log_level = Some(v.clone());
        }
        if let Some(v) = patch.max_log_size_mb {
            self.max_log_size_mb = Some(v);
        }
    }
}
