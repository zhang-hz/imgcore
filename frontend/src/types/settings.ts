export type GpsProvider = 'none' | 'gaode' | 'baidu' | 'google';
export type RawEngine = 'libraw' | 'libraw_rs';
export type OutputFormat = 'jxl' | 'avif' | 'heif' | 'png' | 'jpeg' | 'tiff';
export type ThemeMode = 'light' | 'dark' | 'system';
export type Language = 'en' | 'zh-CN' | 'ja';
export type LogLevelSetting = 'trace' | 'debug' | 'info' | 'warn' | 'error';

export interface AppSettings {
  gpsProvider: GpsProvider;
  gpsApiKeys: Record<string, string>;
  smartDebounceMs: number;
  thumbnailCacheMb: number;
  rawEngine: RawEngine;
  defaultOutputFormat: OutputFormat;
  defaultOutputDir: string;
  defaultJxlEffort: number;
  defaultJxlDistance: number;
  defaultAvifQuality: number;
  defaultHeifQuality: number;
  // 审计 F04：autoSaveIntervalMs 已移除——后端无自动保存间隔设置，
  // 保存该字段零效果（前端无 autosave 机制，固定 5s 语义不存在）。
  thumbnailSize: 'tiny' | 'small' | 'medium' | 'large';
  showGrid: boolean;
  snapToGrid: boolean;
  gridSize: number;
  themeMode: ThemeMode;
  language: Language;
  // --- F31：settings-dialog-design 规格补齐字段 ---
  /** General 页签：Debounce (ms)——预览/输入防抖（与后端 smart_debounce_ms 同源） */
  debounceMs: number;
  /** General 页签：Preview Cache (MB) */
  previewCacheMb: number;
  /** General 页签：Auto Clear——缓存自动清理开关 */
  autoClearCache: boolean;
  /** Backend 页签：Worker Threads */
  workerThreads: number;
  /** Backend 页签：Memory Budget (MB) */
  memoryBudgetMb: number;
  /** Backend 页签：GPU Acceleration */
  gpuAcceleration: boolean;
  /** Output 页签：JPEG Quality */
  defaultJpegQuality: number;
  /** Advanced 页签：Plugin Directory */
  pluginDirectory: string;
  /** Advanced 页签：Log Level */
  logLevel: LogLevelSetting;
  /** Advanced 页签：Max Log Size (MB) */
  maxLogSizeMb: number;
}

export const DefaultSettings: AppSettings = {
  gpsProvider: 'none',
  gpsApiKeys: {},
  smartDebounceMs: 100,
  thumbnailCacheMb: 100,
  rawEngine: 'libraw',
  defaultOutputFormat: 'jxl',
  defaultOutputDir: '',
  defaultJxlEffort: 7,
  defaultJxlDistance: 1.0,
  defaultAvifQuality: 90,
  defaultHeifQuality: 90,
  thumbnailSize: 'medium',
  showGrid: true,
  snapToGrid: true,
  gridSize: 20,
  themeMode: 'dark',
  language: 'en',
  debounceMs: 100,
  previewCacheMb: 256,
  autoClearCache: true,
  workerThreads: 8,
  memoryBudgetMb: 4096,
  gpuAcceleration: true,
  defaultJpegQuality: 90,
  pluginDirectory: '',
  logLevel: 'info',
  maxLogSizeMb: 50,
};
