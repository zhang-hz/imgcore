import { lazy, Suspense, useEffect } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { TitleBar } from './components/layout/TitleBar';
import { StatusBar } from './components/layout/StatusBar';
import { ToastContainer } from './components/shared/Toast';
import { ErrorBoundary } from './components/common/ErrorBoundary';
import { useAppStore } from './stores/useAppStore';
import { usePipelineStore } from './stores/usePipelineStore';
import { useFilmstripStore } from './stores/useFilmstripStore';
import { useBatchStore } from './stores/useBatchStore';
import { useSettingsStore } from './stores/useSettingsStore';
import { usePluginStore } from './stores/usePluginStore';
import { useToastStore } from './stores/useToastStore';
import { useLogStore } from './stores/useLogStore';
import { setupEventListeners, registerEventStores, teardownEventListeners } from './api/events';
import { useKeyboard } from './hooks/useKeyboard';

// Route-level code splitting: each view is loaded on demand, so the initial
// bundle stays small and only the active route's chunk is fetched.
const LibraryView = lazy(() => import('./routes/LibraryView').then((m) => ({ default: m.LibraryView })));
const DevelopView = lazy(() => import('./routes/DevelopView').then((m) => ({ default: m.DevelopView })));
const BatchView = lazy(() => import('./routes/BatchView').then((m) => ({ default: m.BatchView })));

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100vh',
    width: '100vw',
    overflow: 'hidden',
  },
  main: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
  view: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    animationName: {
      from: { opacity: 0.4 },
      to: { opacity: 1 },
    },
    animationDuration: '150ms',
    animationTimingFunction: 'ease',
  },
});

export function App() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);

  // Wire up event listeners on mount
  useEffect(() => {
    registerEventStores({
      onBatchProgress: (p) => {
        useBatchStore.getState().onBatchProgress(p);
      },
      onPreviewUpdated: (p) => {
        usePipelineStore.getState().onPreviewUpdated(p);
        // F5（spec §16）：preview_updated 携带 logs 增量——与 onLogEntry 相同的
        // snake→camel 映射（后端 serde 序列化为 snake_case）
        if (p.logs && p.logs.length > 0) {
          useLogStore.getState().addMany(p.logs.map((e) => ({
            ts: e.ts, source: 'backend' as const, level: e.level, code: e.code, message: e.message,
            batchId: e.batch_id, fileId: e.file_id, executionId: e.execution_id,
            nodeId: e.node_id, durationMs: e.duration_ms,
          })));
        }
      },
      onThumbnailReady: (p) => {
        useFilmstripStore.getState().onThumbnailReady(p);
      },
      onStateChanged: () => useAppStore.getState().onStateChanged(),
      onSettingsChanged: () => useSettingsStore.getState().onSettingsChanged(),
      // 后端 entry 为 snake_case（serde），显式映射为 LogEntry 的 camelCase 契约
      onLogEntry: (p) => {
        const e = p.entry;
        useLogStore.getState().addMany([{
          ts: e.ts, source: 'backend', level: e.level, code: e.code, message: e.message,
          batchId: e.batch_id, fileId: e.file_id, executionId: e.execution_id,
          nodeId: e.node_id, durationMs: e.duration_ms,
        }]);
      },
    });
    setupEventListeners();

    // E2E 测试钩子：暴露 store 供 E2E spec 访问（WebDriver 无法注入函数，
    // 测试经 window.__stores 驱动 store 刷新（files_add 后 loadFiles）；
    // useBatchStore 为 10-backend-real CP8/CP9 的暂停/恢复/重试入口）
    window.__stores = { useLogStore, useToastStore, useAppStore, usePipelineStore, useBatchStore };

    return () => {
      teardownEventListeners();
    };
  }, []);

  // Initialize: load files, plugins, settings
  useEffect(() => {
    const init = async () => {
      try {
        await useAppStore.getState().loadFiles();
        await usePluginStore.getState().loadPlugins();
        await usePluginStore.getState().loadCategories();
        await useAppStore.getState().pingBackend();
        useAppStore.getState().loadSystemInfo();
      } catch (e) {
        console.warn('Init warning (Tauri backend may not be available):', e);
        useToastStore.getState().showToast({
          type: 'warning',
          title: 'Backend unavailable',
          message: '无法连接后端，部分功能不可用',
        });
      }
    };
    init();
  }, []);

  // Keyboard shortcuts
  useKeyboard([
    { key: '1', ctrl: true, handler: () => useAppStore.getState().setMode('library'), description: 'Library mode' },
    { key: '2', ctrl: true, handler: () => useAppStore.getState().setMode('develop'), description: 'Develop mode' },
    { key: '3', ctrl: true, handler: () => useAppStore.getState().setMode('batch'), description: 'Batch mode' },
    { key: 'b', ctrl: true, handler: () => { /* toggle filmstrip — will be wired later */ }, description: 'Toggle Filmstrip' },
    { key: 's', ctrl: true, handler: () => usePipelineStore.getState().saveGraph(), description: 'Save pipeline' },
    { key: 'z', ctrl: true, handler: () => usePipelineStore.getState().undo(), description: 'Undo' },
    { key: 'z', ctrl: true, shift: true, handler: () => usePipelineStore.getState().redo(), description: 'Redo' },
    { key: 'a', ctrl: true, handler: () => {
      const { files } = useAppStore.getState();
      files.forEach((f, i) => useAppStore.getState().selectFile(f.id, i > 0));
    }, description: 'Select all files' },

    { key: 'Escape', handler: () => {
      useAppStore.getState().clearSelection();
      useFilmstripStore.getState().clearSelection();
    }, description: 'Clear selection' },

    { key: 'Delete', handler: () => {
      const { selectedFileIds, mode } = useAppStore.getState();
      // Library mode: delete selected files
      if (mode === 'library' && selectedFileIds.size > 0) {
        useAppStore.getState().removeFilesById(Array.from(selectedFileIds));
        return;
      }
      // Pipeline mode: delete selected node
      const sel = usePipelineStore.getState().selectedNodeId;
      if (sel) usePipelineStore.getState().removeNode(sel);
    }, description: 'Delete selected node or files' },
    { key: ',', ctrl: true, handler: () => {
      window.dispatchEvent(new CustomEvent('imgcore:open-settings'));
    }, description: 'Open settings' },
  ]);

  // 5s health check
  useEffect(() => {
    const interval = setInterval(() => {
      useAppStore.getState().pingBackend();
    }, 5000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className={styles.root}>
      <TitleBar />
      <div className={styles.main}>
        <Suspense fallback={<div style={{ padding: 40, textAlign: 'center' }}>Loading...</div>}>
          {mode === 'library' && (
            <div key="library" className={styles.view}>
              <ErrorBoundary>
                <LibraryView />
              </ErrorBoundary>
            </div>
          )}
          {mode === 'develop' && (
            <div key="develop" className={styles.view} data-testid="develop-view">
              <ErrorBoundary>
                <DevelopView />
              </ErrorBoundary>
            </div>
          )}
          {mode === 'batch' && (
            <div key="batch" className={styles.view}>
              <ErrorBoundary>
                <BatchView />
              </ErrorBoundary>
            </div>
          )}
        </Suspense>
      </div>
      <StatusBar />
      <ToastContainer />
    </div>
  );
}
