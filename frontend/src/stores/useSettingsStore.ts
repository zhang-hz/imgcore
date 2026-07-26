import { create } from 'zustand';
import type { AppSettings } from '../types/settings';
import { DefaultSettings } from '../types/settings';
import { settingsApi, type Settings } from '../api/settings';

export interface SettingsState {
  // --- V1 properties (kept for backward compatibility) ---
  settings: AppSettings;
  setSettings: (settings: Partial<AppSettings>) => void;
  resetSettings: () => void;
  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;
  loadSettings: () => Promise<void>;
  saveSettings: () => Promise<void>;

  // --- V2 properties (settings API) ---
  isDirty: boolean;
  activeTab: 'general' | 'backend' | 'output' | 'advanced';

  updateSetting: <K extends keyof Settings>(key: K, value: Settings[K]) => void;
  setActiveTab: (tab: string) => void;
  onSettingsChanged: () => void;
}

export const useSettingsStore = create<SettingsState>()((set, get) => ({
  // --- V1 state & methods ---
  settings: { ...DefaultSettings },
  setSettings: (partial) =>
    set((s) => ({ settings: { ...s.settings, ...partial } })),
  resetSettings: () => {
    set({ settings: { ...DefaultSettings }, isDirty: true });
  },
  isLoading: false,
  setIsLoading: (loading) => set({ isLoading: loading }),
  loadSettings: async () => {
    set({ isLoading: true });
    try {
      const settings = await settingsApi.get();
      set({ settings: { ...DefaultSettings, ...(settings as Partial<AppSettings>) }, isDirty: false });
    } catch (e) {
      console.warn('Failed to load settings from backend, using defaults:', e);
    } finally {
      set({ isLoading: false });
    }
  },
  saveSettings: async () => {
    try {
      const { settings } = get();
      await settingsApi.set(settings as unknown as Settings);
      set({ isDirty: false });
    } catch (e) {
      console.error('Failed to save settings:', e);
      throw e;
    }
  },

  // --- V2 state & methods ---
  isDirty: false,
  activeTab: 'general',

  updateSetting: (key, value) => {
    set((s) => ({
      settings: { ...s.settings, [key]: value as unknown } as AppSettings,
      isDirty: true,
    }));
  },

  setActiveTab: (tab) => set({ activeTab: tab as SettingsState['activeTab'] }),

  onSettingsChanged: () => {
    // Reload when backend notifies of changes
    get().loadSettings();
  },
}));
