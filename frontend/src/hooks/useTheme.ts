import { useSettingsStore } from '../stores/useSettingsStore';

export function useTheme() {
  const themeMode = useSettingsStore((s) => s.settings.themeMode ?? 'dark');

  const effectiveTheme: 'dark' | 'light' = (() => {
    if (themeMode === 'system') {
      return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    }
    return themeMode;
  })();

  return { theme: themeMode, effectiveTheme };
}
