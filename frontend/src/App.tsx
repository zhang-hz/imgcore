import { lazy, Suspense, useEffect, useState } from 'react';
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
import { useAppEvents } from './hooks/useTauriEvent';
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
  // F07：Ctrl+B / Ctrl+\ 折叠左右面板——状态提升至 App，快捷键与视图共享
  const [filmstripCollapsed, setFilmstripCollapsed] = useState(false);
  const [sidePanelCollapsed, setSidePanelCollapsed] = useState(false);

  // Wire up event listeners on mount（F01：经 useAppEvents hook 统一接线，
  // 替代 App 内联 setup/teardown 重复实现；events.ts 内部有 pending 守卫，
  // StrictMode 双挂载下无双重订阅竞态）
  useAppEvents({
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

  // E2E 测试钩子：暴露 store 供 E2E spec 访问（WebDriver 无法注入函数，
  // 测试经 window.__stores 驱动 store 刷新（files_add 后 loadFiles）；
  // useBatchStore 为 10-backend-real CP8/CP9 的暂停/恢复/重试入口）
  useEffect(() => {
    window.__stores = { useLogStore, useToastStore, useAppStore, usePipelineStore, useBatchStore };
  }, []);

  // Initialize: load files, graph, plugins, settings, groups
  useEffect(() => {
    const init = async () => {
      try {
        await useAppStore.getState().loadFiles();
        // 启动时接线 loadGraph（审计 F02——此前零调用点，后端 active_pipeline
        // 中已保存的管线从不恢复，重启后编辑器恒空；失败时 store 内部
        // console.warn，不阻断启动）。
        await usePipelineStore.getState().loadGraph();
        // 启动时接线 loadSettings（审计 F02——此前零调用点，后端持久化的
        // 设置从不读回；失败时 store 内部 console.warn，不阻断启动）。
        await useSettingsStore.getState().loadSettings();
        await usePluginStore.getState().loadPlugins();
        await usePluginStore.getState().loadCategories();
        // 启动时接线 loadGroups（审计 F02——分组数据源统一 useFilmstripStore，
        // 此前 loadGroups 全库无调用点，ContextBar/GroupChips 启动时分组为空）
        await useFilmstripStore.getState().loadGroups();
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
    // F07：Ctrl+B 折叠 Filmstrip 面板（原 stub 接线）
    { key: 'b', ctrl: true, handler: () => setFilmstripCollapsed((v) => !v), description: 'Toggle Filmstrip' },
    { key: 's', ctrl: true, handler: () => usePipelineStore.getState().saveGraph(), description: 'Save pipeline' },
    { key: 'z', ctrl: true, handler: () => usePipelineStore.getState().undo(), description: 'Undo' },
    { key: 'z', ctrl: true, shift: true, handler: () => usePipelineStore.getState().redo(), description: 'Redo' },
    // F07：Ctrl+A——Develop 模式全选节点（事件驱动 PipelineEditor）；Library 模式保持选文件
    { key: 'a', ctrl: true, handler: () => {
      if (useAppStore.getState().mode === 'develop') {
        window.dispatchEvent(new CustomEvent('imgcore:select-all-nodes'));
      } else {
        const { files } = useAppStore.getState();
        files.forEach((f, i) => useAppStore.getState().selectFile(f.id, i > 0));
      }
    }, description: 'Select all nodes/files' },
    // F07：Ctrl+D 复制选中节点（文档规定；复用 PipelineToolbar 的 duplicateNode 逻辑）
    { key: 'd', ctrl: true, handler: () => {
      if (useAppStore.getState().mode !== 'develop') return;
      const sel = usePipelineStore.getState().selectedNodeId;
      if (sel) void usePipelineStore.getState().duplicateNode(sel, { x: 100, y: 100 });
    }, description: 'Duplicate selected node' },
    // F07：Ctrl+L 自动布局——TODO：无自动布局算法实现（文档规定），预留快捷键
    { key: 'l', ctrl: true, handler: () => {
      console.warn('[Keyboard] Ctrl+L 自动布局尚未实现（文档规定，待布局算法接线）');
    }, description: 'Auto layout (TODO)' },
    // F07：Ctrl+O 加载预设——TODO：预设选择 UI 未接线（文档规定），预留快捷键
    { key: 'o', ctrl: true, handler: () => {
      console.warn('[Keyboard] Ctrl+O 加载预设尚未接线（预设 UI 未实现）');
    }, description: 'Load preset (TODO)' },
    // F07：F6 / Shift+F6 切换视图（文档规定：循环 library → develop → batch）
    { key: 'F6', handler: () => {
      const modes = ['library', 'develop', 'batch'] as const;
      const cur = modes.indexOf(useAppStore.getState().mode as (typeof modes)[number]);
      useAppStore.getState().setMode(modes[(cur + 1) % modes.length]);
    }, description: 'Next view' },
    { key: 'F6', shift: true, handler: () => {
      const modes = ['library', 'develop', 'batch'] as const;
      const cur = modes.indexOf(useAppStore.getState().mode as (typeof modes)[number]);
      useAppStore.getState().setMode(modes[(cur - 1 + modes.length) % modes.length]);
    }, description: 'Previous view' },
    // F07：Ctrl+\ 折叠右侧面板（Develop/Library 的 info/参数面板）
    { key: '\\', ctrl: true, handler: () => setSidePanelCollapsed((v) => !v), description: 'Toggle side panel' },
    // F07：Ctrl+=/-/0 缩放（DAG 编辑器 zoom，经既有 imgcore:zoom-* 事件接线）
    { key: '=', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:zoom-in')), description: 'Zoom in' },
    { key: '-', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:zoom-out')), description: 'Zoom out' },
    { key: '0', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:fit-to-window')), description: 'Fit to window' },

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
                <LibraryView
                  filmstripCollapsed={filmstripCollapsed}
                  onToggleFilmstrip={() => setFilmstripCollapsed((v) => !v)}
                />
              </ErrorBoundary>
            </div>
          )}
          {mode === 'develop' && (
            <div key="develop" className={styles.view} data-testid="develop-view">
              <ErrorBoundary>
                <DevelopView
                  filmstripCollapsed={filmstripCollapsed}
                  onToggleFilmstrip={() => setFilmstripCollapsed((v) => !v)}
                  sidePanelCollapsed={sidePanelCollapsed}
                  onToggleSidePanel={() => setSidePanelCollapsed((v) => !v)}
                />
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
