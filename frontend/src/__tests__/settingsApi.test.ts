import { describe, it, expect } from 'vitest';
import { toFrontend, toBackend } from '../api/settings';
import type { RawSettings } from '../api/settings';
import { DefaultSettings } from '../types/settings';

function fullRawSettings(overrides: Partial<RawSettings> = {}): RawSettings {
  return {
    gps_provider: 'google',
    gps_api_keys: { google: 'key-1' },
    smart_debounce_ms: 250,
    thumbnail_cache_mb: 200,
    raw_engine: 'lib_raw',
    default_output_format: 'avif',
    default_output_dir: '/tmp/out',
    default_jxl_effort: 5,
    default_jxl_distance: 2.0,
    default_avif_quality: 80,
    default_heif_quality: 70,
    theme: 'light',
    language: 'zh-CN',
    preview_cache_mb: 512,
    auto_clear_cache: true,
    worker_threads: 8,
    memory_budget_mb: 2048,
    gpu_acceleration: true,
    default_jpeg_quality: 90,
    plugin_directory: '/plugins',
    log_level: 'debug',
    max_log_size_mb: 64,
    ...overrides,
  };
}

describe('settings api mapping', () => {
  it('toFrontend maps backend snake_case to UI camelCase', () => {
    const s = toFrontend(fullRawSettings());
    expect(s.gpsProvider).toBe('google');
    expect(s.smartDebounceMs).toBe(250);
    expect(s.thumbnailCacheMb).toBe(200);
    expect(s.rawEngine).toBe('libraw');
    expect(s.defaultOutputFormat).toBe('avif');
    expect(s.defaultOutputDir).toBe('/tmp/out');
    expect(s.themeMode).toBe('light');
    expect(s.language).toBe('zh-CN');
  });

  it('toFrontend maps backend raw_engine values to UI values', () => {
    expect(toFrontend(fullRawSettings({ raw_engine: 'libraw_rs' })).rawEngine).toBe('libraw_rs');
    expect(toFrontend(fullRawSettings({ raw_engine: 'lib_raw' })).rawEngine).toBe('libraw');
  });

  it('toBackend sends SettingsDialog-managed fields（审计 F15 + F31 补齐）', () => {
    const patch = toBackend({
      ...DefaultSettings,
      rawEngine: 'libraw',
      gpsApiKeys: { google: 'k' },
    });
    expect(patch.raw_engine).toBe('lib_raw');
    expect(patch.gps_api_keys).toEqual({ google: 'k' });
    expect(patch.theme).toBe(DefaultSettings.themeMode);
    expect(patch.language).toBe(DefaultSettings.language);
    // F31：规格补齐后这些字段已纳入 SettingsDialog 管理列表，必须随保存发送
    // （后端持久化；不再是"未管理字段"，不得省略）
    expect(patch.preview_cache_mb).toBe(DefaultSettings.previewCacheMb);
    expect(patch.auto_clear_cache).toBe(DefaultSettings.autoClearCache);
    expect(patch.worker_threads).toBe(DefaultSettings.workerThreads);
    expect(patch.memory_budget_mb).toBe(DefaultSettings.memoryBudgetMb);
    expect(patch.gpu_acceleration).toBe(DefaultSettings.gpuAcceleration);
    expect(patch.default_jpeg_quality).toBe(DefaultSettings.defaultJpegQuality);
    expect(patch.plugin_directory).toBeNull();
    expect(patch.log_level).toBe(DefaultSettings.logLevel);
    expect(patch.max_log_size_mb).toBe(DefaultSettings.maxLogSizeMb);
  });

  it('toFrontend maps F31 补齐字段（默认值回退）', () => {
    const s = toFrontend(fullRawSettings());
    expect(s.previewCacheMb).toBe(512);
    expect(s.autoClearCache).toBe(true);
    expect(s.workerThreads).toBe(8);
    expect(s.memoryBudgetMb).toBe(2048);
    expect(s.gpuAcceleration).toBe(true);
    expect(s.defaultJpegQuality).toBe(90);
    expect(s.pluginDirectory).toBe('/plugins');
    expect(s.logLevel).toBe('debug');
    expect(s.maxLogSizeMb).toBe(64);
    // 后端缺省时回退默认值
    const fallback = toFrontend(fullRawSettings({ preview_cache_mb: null, worker_threads: null }));
    expect(fallback.previewCacheMb).toBe(256);
    expect(fallback.workerThreads).toBe(8);
  });

  it('toBackend maps libraw_rs to backend snake_case', () => {
    expect(toBackend({ ...DefaultSettings, rawEngine: 'libraw_rs' }).raw_engine).toBe('libraw_rs');
  });

  it('toBackend maps empty output dir to null', () => {
    expect(toBackend({ ...DefaultSettings, defaultOutputDir: '' }).default_output_dir).toBeNull();
    expect(toBackend({ ...DefaultSettings, defaultOutputDir: '/out' }).default_output_dir).toBe('/out');
  });
});
