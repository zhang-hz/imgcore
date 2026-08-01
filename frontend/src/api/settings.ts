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
  gpu_acceleration: boolean | null;
  default_jpeg_quality: number | null;
  plugin_directory: string | null;
  log_level: string | null;
  max_log_size_mb: number | null;
}

// Bidirectional mapping
export function toFrontend(raw: RawSettings): AppSettings {
  return {
    gpsProvider: raw.gps_provider as AppSettings['gpsProvider'],
    gpsApiKeys: raw.gps_api_keys,
    smartDebounceMs: raw.smart_debounce_ms,
    thumbnailCacheMb: raw.thumbnail_cache_mb,
    rawEngine: raw.raw_engine as AppSettings['rawEngine'],
    defaultOutputFormat: raw.default_output_format as AppSettings['defaultOutputFormat'],
    defaultOutputDir: raw.default_output_dir ?? '',
    defaultJxlEffort: raw.default_jxl_effort,
    defaultJxlDistance: raw.default_jxl_distance,
    defaultAvifQuality: raw.default_avif_quality,
    defaultHeifQuality: raw.default_heif_quality,
    // UI-only settings (not persisted on backend): use defaults
    autoSaveIntervalMs: 5000,
    thumbnailSize: 'medium',
    showGrid: true,
    snapToGrid: true,
    gridSize: 20,
    themeMode: (raw.theme ?? 'dark') as AppSettings['themeMode'],
    language: (raw.language ?? 'en') as AppSettings['language'],
  };
}

export function toBackend(settings: AppSettings): RawSettings {
  return {
    gps_provider: settings.gpsProvider,
    gps_api_keys: settings.gpsApiKeys,
    smart_debounce_ms: settings.smartDebounceMs,
    thumbnail_cache_mb: settings.thumbnailCacheMb,
    raw_engine: settings.rawEngine,
    default_output_format: settings.defaultOutputFormat,
    default_output_dir: settings.defaultOutputDir || null,
    default_jxl_effort: settings.defaultJxlEffort,
    default_jxl_distance: settings.defaultJxlDistance,
    default_avif_quality: settings.defaultAvifQuality,
    default_heif_quality: settings.defaultHeifQuality,
    theme: settings.themeMode,
    language: settings.language,
    preview_cache_mb: null,
    auto_clear_cache: null,
    worker_threads: null,
    gpu_acceleration: null,
    default_jpeg_quality: null,
    plugin_directory: null,
    log_level: null,
    max_log_size_mb: null,
  };
}

export const settingsApi = {
  get: () => api.invoke<RawSettings>('settings_get'),
  set: (value: RawSettings) => api.invoke<void>('settings_set', { value }),
};
