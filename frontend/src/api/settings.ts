import { api } from './client';

export interface Settings {
  theme: string;
  language: string;
  preview_cache_mb: number;
  auto_clear_cache: boolean;
  worker_threads: number;
  gpu_acceleration: boolean;
  default_jpeg_quality: number;
  // ... all settings from the backend
  [key: string]: unknown;
}

export const settingsApi = {
  get: () => api.invoke<Settings>('settings.get'),
  set: (value: Settings) => api.invoke<void>('settings.set', { value }),
};
