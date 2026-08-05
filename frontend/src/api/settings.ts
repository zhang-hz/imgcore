import { api } from './client';
import type { AppSettings } from '../types/settings';

// Backend's snake_case format (mirrors crates/imgcore-state/src/settings.rs)
export interface RawSettings {
  gps_provider: string;
  gps_api_keys: Record<string, string>;
  smart_debounce_ms: number;
  thumbnail_cache_mb: number;
  raw_engine: string;
  default_output_format: string;
  default_output_dir: string | null;
  default_jxl_effort: number;
  default_jxl_distance: number;
  default_avif_quality: number;
  default_heif_quality: number;
  theme: string | null;
  language: string | null;
  preview_cache_mb: number | null;
  auto_clear_cache: boolean | null;
  worker_threads: number | null;
  memory_budget_mb: number | null;
  gpu_acceleration: boolean | null;
  default_jpeg_quality: number | null;
  plugin_directory: string | null;
  log_level: string | null;
  max_log_size_mb: number | null;
}

// settings_set 的合并载荷（审计 F15）：只序列化 SettingsDialog 实际管理的
// 字段；后端未管理字段保留现值。F31 补齐规格字段后，新字段一并纳入
// 管理列表（toBackend 发送，不再只发旧 12 项）。
export interface SettingsPatch {
  gps_provider?: string;
  gps_api_keys?: Record<string, string>;
  smart_debounce_ms?: number;
  thumbnail_cache_mb?: number;
  raw_engine?: string;
  default_output_format?: string;
  default_output_dir?: string | null;
  default_jxl_effort?: number;
  default_jxl_distance?: number;
  default_avif_quality?: number;
  default_heif_quality?: number;
  theme?: string | null;
  language?: string | null;
  // --- F31：规格补齐字段 ---
  preview_cache_mb?: number;
  auto_clear_cache?: boolean;
  worker_threads?: number;
  memory_budget_mb?: number;
  gpu_acceleration?: boolean;
  default_jpeg_quality?: number;
  plugin_directory?: string | null;
  log_level?: string | null;
  max_log_size_mb?: number;
}

// Bidirectional mapping
export function toFrontend(raw: RawSettings): AppSettings {
  return {
    gpsProvider: raw.gps_provider as AppSettings['gpsProvider'],
    gpsApiKeys: raw.gps_api_keys,
    smartDebounceMs: raw.smart_debounce_ms,
    thumbnailCacheMb: raw.thumbnail_cache_mb,
    // 后端 RawEngine 为 snake_case（lib_raw / libraw_rs），映射为 UI 用值
    rawEngine: (raw.raw_engine === 'libraw_rs' ? 'libraw_rs' : 'libraw') as AppSettings['rawEngine'],
    defaultOutputFormat: raw.default_output_format as AppSettings['defaultOutputFormat'],
    defaultOutputDir: raw.default_output_dir ?? '',
    defaultJxlEffort: raw.default_jxl_effort,
    defaultJxlDistance: raw.default_jxl_distance,
    defaultAvifQuality: raw.default_avif_quality,
    defaultHeifQuality: raw.default_heif_quality,
    // UI-only settings (not persisted on backend): use defaults
    // 审计 F04：autoSaveIntervalMs 已移除（保存零效果）；thumbnailSize 保留
    // 并已接线到缩略图请求尺寸（useFilmstripStore.loadThumbnails）。
    thumbnailSize: 'medium',
    showGrid: true,
    snapToGrid: true,
    gridSize: 20,
    themeMode: (raw.theme ?? 'dark') as AppSettings['themeMode'],
    language: (raw.language ?? 'en') as AppSettings['language'],
    // --- F31：规格补齐字段（后端可管理字段回读） ---
    debounceMs: raw.smart_debounce_ms,
    previewCacheMb: raw.preview_cache_mb ?? 256,
    autoClearCache: raw.auto_clear_cache ?? true,
    workerThreads: raw.worker_threads ?? 8,
    memoryBudgetMb: raw.memory_budget_mb ?? 4096,
    gpuAcceleration: raw.gpu_acceleration ?? true,
    defaultJpegQuality: raw.default_jpeg_quality ?? 90,
    pluginDirectory: raw.plugin_directory ?? '',
    logLevel: (raw.log_level ?? 'info') as AppSettings['logLevel'],
    maxLogSizeMb: raw.max_log_size_mb ?? 50,
  };
}

export function toBackend(settings: AppSettings): SettingsPatch {
  return {
    gps_provider: settings.gpsProvider,
    gps_api_keys: settings.gpsApiKeys,
    smart_debounce_ms: settings.smartDebounceMs,
    thumbnail_cache_mb: settings.thumbnailCacheMb,
    raw_engine: settings.rawEngine === 'libraw_rs' ? 'libraw_rs' : 'lib_raw',
    default_output_format: settings.defaultOutputFormat,
    default_output_dir: settings.defaultOutputDir || null,
    default_jxl_effort: settings.defaultJxlEffort,
    default_jxl_distance: settings.defaultJxlDistance,
    default_avif_quality: settings.defaultAvifQuality,
    default_heif_quality: settings.defaultHeifQuality,
    theme: settings.themeMode,
    language: settings.language,
    // --- F31：规格补齐字段——加入 toBackend 管理列表（后端持久化） ---
    preview_cache_mb: settings.previewCacheMb,
    auto_clear_cache: settings.autoClearCache,
    worker_threads: settings.workerThreads,
    memory_budget_mb: settings.memoryBudgetMb,
    gpu_acceleration: settings.gpuAcceleration,
    default_jpeg_quality: settings.defaultJpegQuality,
    plugin_directory: settings.pluginDirectory || null,
    log_level: settings.logLevel,
    max_log_size_mb: settings.maxLogSizeMb,
  };
}

export const settingsApi = {
  get: () => api.invoke<RawSettings>('settings_get'),
  set: (value: SettingsPatch) => api.invoke<void>('settings_set', { value }),
};
