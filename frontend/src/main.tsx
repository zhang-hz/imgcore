import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import { FluentProvider, webDarkTheme, webLightTheme } from '@fluentui/react-components';
import { useTheme } from './hooks/useTheme';
import './styles/tokens.css';
import './styles/theme.css';

// F07：主题设置生效——useTheme 的 effectiveTheme 驱动 FluentProvider
// （dark/light/system 跟随 prefers-color-scheme），并同步 document 的
// data-theme 属性供 CSS 变量切换（theme.css 的 [data-theme='light'] 覆盖）
function Root() {
  const { effectiveTheme } = useTheme();
  React.useEffect(() => {
    document.documentElement.dataset.theme = effectiveTheme;
  }, [effectiveTheme]);
  return (
    <FluentProvider theme={effectiveTheme === 'light' ? webLightTheme : webDarkTheme}>
      <App />
    </FluentProvider>
  );
}

const rootElement = document.getElementById('root');
if (!rootElement) throw new Error('Root element not found');

ReactDOM.createRoot(rootElement).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);

if (import.meta.env.DEV) {
  (window as any).__TEST_ADD_FILES = async (paths: string[]) => {
    const { useAppStore } = await import('./stores/useAppStore');
    await useAppStore.getState().addFilePaths?.(paths);
  };
}
