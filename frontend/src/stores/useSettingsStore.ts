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
  /** 是否已从后端加载过真实配置（审计 F02——loadSettings 零调用点时
   *  对话框恒显默认值；成功加载后才置 true，失败保持 false 以便下次重试）。 */
  hasLoaded: boolean;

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
    hasLoaded: false,

    loadSettings: async () => {
      set({ isLoading: true });
      try {
        const raw = await settingsApi.get();
        const settings = toFrontend(raw);
        set({ settings, isDirty: false, hasLoaded: true });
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
