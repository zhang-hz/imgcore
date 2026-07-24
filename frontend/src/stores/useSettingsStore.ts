import { create } from 'zustand';
import type { AppSettings } from '../types/settings';
import { DefaultSettings } from '../types/settings';

export interface SettingsState {
  settings: AppSettings;
  setSettings: (settings: Partial<AppSettings>) => void;
  resetSettings: () => void;
  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;
  loadSettings: () => Promise<void>;
  saveSettings: () => Promise<void>;
}

export const useSettingsStore = create<SettingsState>()((set, get) => ({
  settings: { ...DefaultSettings },
  setSettings: (partial) =>
    set((s) => ({ settings: { ...s.settings, ...partial }, isDirty: true })),
  resetSettings: () => set({ settings: { ...DefaultSettings } }),
  isLoading: false,
  setIsLoading: (loading) => set({ isLoading: loading }),
  loadSettings: async () => {
    set({ isLoading: true });
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const result = await invoke('get_settings');
      set({ settings: { ...DefaultSettings, ...(result as Partial<AppSettings>) } });
    } catch (e) {
      console.warn('Failed to load settings from backend, using defaults:', e);
    } finally {
      set({ isLoading: false });
    }
  },
  saveSettings: async () => {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('set_settings', { value: get().settings });
    } catch (e) {
      console.error('Failed to save settings:', e);
    }
  },
}));
