import { useEffect, useState } from 'react';
import { useSettingsStore } from '../stores/useSettingsStore';

export function useTheme() {
  const themeMode = useSettingsStore((s) => s.settings.themeMode ?? 'dark');
  // F07：system 模式跟随系统偏好——监听 prefers-color-scheme 变化实时切换
  const [systemDark, setSystemDark] = useState(() =>
    window.matchMedia('(prefers-color-scheme: dark)').matches,
  );

  useEffect(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  }, []);

  const effectiveTheme: 'dark' | 'light' =
    themeMode === 'system' ? (systemDark ? 'dark' : 'light') : themeMode;

  return { theme: themeMode, effectiveTheme };
}
