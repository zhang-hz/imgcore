import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { AppSettings } from '../types/settings';
import { DefaultSettings } from '../types/settings';
import { settingsApi, toFrontend, toBackend } from '../api/settings';

export interface SettingsState {
  settings: AppSettings;
  isDirty: boolean;
  activeTab: 'general' | 'backend' | 'output' | 'advanced';
  isLoading: boolean;

  loadSettings: () => Promise<void>;
  saveSettings: () => Promise<void>;
  setSettings: (settings: Partial<AppSettings>) => void;
  updateSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => void;
  resetSettings: () => void;
  setActiveTab: (tab: string) => void;
  onSettingsChanged: () => void;
}

export const useSettingsStore = create<SettingsState>()(
  subscribeWithSelector((set, get) => ({
    settings: { ...DefaultSettings },
    isDirty: false,
    activeTab: 'general',
    isLoading: false,

    loadSettings: async () => {
      set({ isLoading: true });
      try {
        const raw = await settingsApi.get();
        const settings = toFrontend(raw);
        set({ settings, isDirty: false });
      } catch (e) {
        console.warn('Failed to load settings from backend, using defaults:', e);
      } finally {
        set({ isLoading: false });
      }
    },

    saveSettings: async () => {
      try {
        const { settings } = get();
        const raw = toBackend(settings);
        await settingsApi.set(raw);
        set({ isDirty: false });
      } catch (e) {
        console.error('Failed to save settings:', e);
        throw e;
      }
    },

    setSettings: (partial) =>
      set((s) => ({ settings: { ...s.settings, ...partial } })),

    updateSetting: (key, value) =>
      set((s) => ({
        settings: { ...s.settings, [key]: value },
        isDirty: true,
      })),

    resetSettings: () => {
      set({ settings: { ...DefaultSettings }, isDirty: true });
    },

    setActiveTab: (tab) => set({ activeTab: tab as SettingsState['activeTab'] }),

    onSettingsChanged: () => {
      get().loadSettings();
    },
  })),
);
