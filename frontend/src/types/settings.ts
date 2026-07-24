export type GpsProvider = 'none' | 'gaode' | 'baidu' | 'google';
export type RawEngine = 'libraw' | 'libraw_rs';
export type OutputFormat = 'jxl' | 'avif' | 'heif' | 'png' | 'jpeg' | 'tiff';
export type ThemeMode = 'light' | 'dark' | 'system';
export type Language = 'en' | 'zh-CN' | 'ja';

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
  autoSaveIntervalMs: number;
  thumbnailSize: 'tiny' | 'small' | 'medium' | 'large';
  showGrid: boolean;
  snapToGrid: boolean;
  gridSize: number;
  themeMode: ThemeMode;
  language: Language;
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
  autoSaveIntervalMs: 5000,
  thumbnailSize: 'medium',
  showGrid: true,
  snapToGrid: true,
  gridSize: 20,
  themeMode: 'dark',
  language: 'en',
};
