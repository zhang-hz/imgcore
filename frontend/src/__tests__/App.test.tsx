import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, cleanup, act, waitFor, fireEvent } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { listen } from '@tauri-apps/api/event';
import { App } from '../App';
import { useAppStore } from '../stores/useAppStore';
import { useBatchStore } from '../stores/useBatchStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';
import { useLogStore } from '../stores/useLogStore';
import { usePipelineStore } from '../stores/usePipelineStore';
import { usePluginStore } from '../stores/usePluginStore';
import { useSettingsStore } from '../stores/useSettingsStore';
import type { LogEntryPayload } from '../types/events';

// Mock Tauri event module
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(() => Promise.resolve([])),
}));

vi.mock('../api/batch', () => ({
  batchApi: {
    status: vi.fn().mockResolvedValue({
      batch_id: '',
      state: 'idle',
      items: [],
      total: 0,
      done: 0,
      success: 0,
      failed: 0,
      elapsed_sec: 0,
      eta_sec: null,
      stages: [],
    }),
  },
}));

// 后端 settings_get 返回完整 snake_case 载荷（审计 F02：App init 必须接线 loadSettings）
const mockSettingsGet = vi.hoisted(() => vi.fn().mockResolvedValue({
  gps_provider: 'none',
  gps_api_keys: {},
  smart_debounce_ms: 100,
  thumbnail_cache_mb: 100,
  raw_engine: 'lib_raw',
  default_output_format: 'jxl',
  default_output_dir: null,
  default_jxl_effort: 7,
  default_jxl_distance: 1.0,
  default_avif_quality: 90,
  default_heif_quality: 90,
  theme: 'light',
  language: 'en',
  preview_cache_mb: null,
  auto_clear_cache: null,
  worker_threads: null,
  gpu_acceleration: null,
  default_jpeg_quality: null,
  plugin_directory: null,
  log_level: null,
  max_log_size_mb: null,
}));

vi.mock('../api/settings', async (importOriginal) => {
  const mod = await importOriginal<typeof import('../api/settings')>();
  return { ...mod, settingsApi: { get: mockSettingsGet, set: vi.fn() } };
});

// 审计 F02：App init 序列接线 loadGraph/loadGroups——mock 后端图与分组，
// 验证启动即恢复已保存管线与分组
const mockPipelineGetGraph = vi.hoisted(() => vi.fn().mockResolvedValue({ format_version: 1, nodes: [], edges: [] }));
vi.mock('../api/pipeline', () => ({
  pipelineApi: {
    getGraph: mockPipelineGetGraph,
    setGraph: vi.fn().mockResolvedValue('ok'),
    save: vi.fn().mockResolvedValue('preset-1'),
    load: vi.fn(),
    addNode: vi.fn(),
    removeNode: vi.fn(),
    connectNodes: vi.fn(),
    disconnectNodes: vi.fn(),
    renameNode: vi.fn(),
    copyNode: vi.fn(),
    duplicateNode: vi.fn(),
    toggleNode: vi.fn(),
    setParams: vi.fn(),
    getParams: vi.fn(),
    execute: vi.fn(),
    validate: vi.fn(),
    status: vi.fn(),
    logs: vi.fn(),
  },
}));

const mockGroupsList = vi.hoisted(() => vi.fn().mockResolvedValue([]));
vi.mock('../api/groups', () => ({
  groupsApi: {
    list: mockGroupsList,
    create: vi.fn(),
    rename: vi.fn(),
    remove: vi.fn(),
    addFiles: vi.fn(),
    removeFiles: vi.fn(),
    setColor: vi.fn(),
  },
}));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('App', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    cleanup();
    useAppStore.setState(useAppStore.getInitialState());
    useBatchStore.setState(useBatchStore.getInitialState());
    usePipelineStore.setState(usePipelineStore.getInitialState());
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
    usePluginStore.setState({
      plugins: [],
      filteredPlugins: [],
      searchQuery: '',
      selectedCategory: null,
      schemas: {},
    });
    useSettingsStore.setState({ hasLoaded: false, isLoading: false });
    mockSettingsGet.mockClear();
    mockPipelineGetGraph.mockClear();
    mockGroupsList.mockClear();
  });

  it('init 序列接线 loadSettings，启动即读回后端持久化配置（审计 F02）', async () => {
    withFluent(<App />);
    // loadSettings 在 init 序列中位于 loadFiles 等 await 之后，异步触发
    await waitFor(() => expect(mockSettingsGet).toHaveBeenCalled());
    await waitFor(() => expect(useSettingsStore.getState().hasLoaded).toBe(true));
    expect(useSettingsStore.getState().settings.themeMode).toBe('light');
  });

  it('init 序列接线 loadGraph：启动即恢复后端已保存管线（审计 F02）', async () => {
    mockPipelineGetGraph.mockResolvedValue({
      format_version: 1,
      nodes: [{ id: 'n1', op_id: 'exposure', params: { exposure: 1.5 }, enabled: true, position: { x: 10, y: 20 } }],
      edges: [],
    });
    withFluent(<App />);
    await waitFor(() => expect(mockPipelineGetGraph).toHaveBeenCalled());
    // 后端 PersistedGraph → 前端节点（type/data 补齐，F11 契约）
    await waitFor(() => expect(usePipelineStore.getState().nodes.length).toBe(1));
    const node = usePipelineStore.getState().nodes[0];
    expect(node.op_id).toBe('exposure');
    expect(node.type).toBe('operator');
    expect(node.position).toEqual({ x: 10, y: 20 });
  });

  it('init 序列接线 loadGroups：启动即加载分组到 useFilmstripStore（审计 F02）', async () => {
    mockGroupsList.mockResolvedValue([
      { id: 'g1', name: 'Favorites', fileIds: [], file_ids: [], createdAt: 1000, created_at: 1000 },
    ]);
    withFluent(<App />);
    await waitFor(() => expect(mockGroupsList).toHaveBeenCalled());
    await waitFor(() => expect(useFilmstripStore.getState().groups.length).toBe(1));
    expect(useFilmstripStore.getState().groups[0].name).toBe('Favorites');
  });

  it('renders without crashing', () => {
    expect(() => withFluent(<App />)).not.toThrow();
  });

  it('renders the TitleBar with app name', () => {
    withFluent(<App />);
    expect(screen.getByText('PhotoPipeline')).toBeDefined();
  });

  it('renders the StatusBar mode indicator', () => {
    withFluent(<App />);
    // Default mode is 'develop', both TitleBar and StatusBar show "Develop"
    expect(screen.getAllByText('Develop').length).toBeGreaterThanOrEqual(1);
  });

  it('renders DevelopView by default', async () => {
    withFluent(<App />);
    // PipelineEditor toolbar title (route is lazy-loaded, so await it)
    expect(await screen.findByText('PIPELINE')).toBeDefined();
  });

  it('renders LibraryView in library mode', async () => {
    withFluent(<App />);
    act(() => { useAppStore.getState().setMode('library'); });
    // FilmstripPanel and GalleryGrid both show this text in empty state
    expect((await screen.findAllByText('Import images to get started')).length).toBeGreaterThanOrEqual(1);
    expect(await screen.findByText('Select an image to view details')).toBeDefined();
  });

  it('renders BatchView in batch mode', async () => {
    withFluent(<App />);
    act(() => { useAppStore.getState().setMode('batch'); });
    expect(await screen.findByText('No files in batch queue')).toBeDefined();
  });

  it('maps backend log_entry snake_case fields to camelCase LogEntry contract', async () => {
    withFluent(<App />);

    // App 挂载后 setupEventListeners 已通过 mocked listen 注册 'app_event'
    const listenMock = vi.mocked(listen);
    const call = listenMock.mock.calls.find(([event]) => event === 'app_event');
    expect(call).toBeDefined();
    const emit = call![1] as (event: { payload: LogEntryPayload }) => void;

    // 与后端 serde 序列化一致的 snake_case payload（T3a/T3b log_entry 桥）
    const payload: LogEntryPayload = {
      kind: 'log_entry',
      entry: {
        ts: 1234,
        level: 'info',
        code: 'decode_done',
        message: 'ok',
        batch_id: 'batch-1',
        file_id: 'file-1',
        execution_id: 'exec-1',
        node_id: 'node-1',
        duration_ms: 42,
      },
    };
    act(() => { emit({ payload }); });

    const entry = useLogStore.getState().byCode('decode_done')[0];
    expect(entry).toBeDefined();
    expect(entry.batchId).toBe('batch-1');
    expect(entry.fileId).toBe('file-1');
    expect(entry.executionId).toBe('exec-1');
    expect(entry.nodeId).toBe('node-1');
    expect(entry.durationMs).toBe(42);
    expect(entry.source).toBe('backend');
    // snake_case 不得泄漏进契约字段
    expect((entry as unknown as Record<string, unknown>).batch_id).toBeUndefined();

    // E2E 流必须携带 camelCase（spec §8.3）
    const stream = (window as any).__E2E_LOG_STREAM as Array<{ code: string; batchId?: string; durationMs?: number }>;
    const streamed = stream.find((e) => e.code === 'decode_done');
    expect(streamed?.batchId).toBe('batch-1');
    expect(streamed?.durationMs).toBe(42);
  });

  describe('F07：文档快捷键接线', () => {
    it('Ctrl+B 折叠 Filmstrip（原 stub 接线）', async () => {
      withFluent(<App />);
      await screen.findByText('PIPELINE');
      // Develop 模式左侧 filmstrip 面板初始展开
      expect(screen.getByTestId('filmstrip-panel')).toBeInTheDocument();
      fireEvent.keyDown(window, { key: 'b', ctrlKey: true });
      // 折叠后 ResizablePanel 渲染 collapsed 形态
      expect(await screen.findByTestId('resizable-panel-collapsed')).toBeInTheDocument();
      fireEvent.keyDown(window, { key: 'b', ctrlKey: true });
      expect(screen.queryByTestId('resizable-panel-collapsed')).toBeNull();
    });

    it('Ctrl+, 打开设置对话框（imgcore:open-settings 事件有监听者）', async () => {
      withFluent(<App />);
      await screen.findByText('PIPELINE');
      expect(screen.queryByTestId('settings-dialog')).toBeNull();
      fireEvent.keyDown(window, { key: ',', ctrlKey: true });
      expect(await screen.findByTestId('settings-dialog')).toBeInTheDocument();
    });

    it('F6/Shift+F6 切换视图（循环 library → develop → batch，默认 develop 起始）', async () => {
      withFluent(<App />);
      await screen.findByText('PIPELINE');
      // 默认 mode=develop → F6 下一个为 batch，Shift+F6 上一个为 library
      fireEvent.keyDown(window, { key: 'F6' });
      await waitFor(() => expect(useAppStore.getState().mode).toBe('batch'));
      fireEvent.keyDown(window, { key: 'F6', shiftKey: true });
      await waitFor(() => expect(useAppStore.getState().mode).toBe('develop'));
      fireEvent.keyDown(window, { key: 'F6', shiftKey: true });
      await waitFor(() => expect(useAppStore.getState().mode).toBe('library'));
    });

    it('Ctrl+= 派发 imgcore:zoom-in 缩放事件', async () => {
      const onZoom = vi.fn();
      window.addEventListener('imgcore:zoom-in', onZoom);
      withFluent(<App />);
      fireEvent.keyDown(window, { key: '=', ctrlKey: true });
      expect(onZoom).toHaveBeenCalledTimes(1);
      window.removeEventListener('imgcore:zoom-in', onZoom);
    });

    it('Ctrl+D 复制选中节点（duplicateNode 接线）', async () => {
      withFluent(<App />);
      await screen.findByText('PIPELINE');
      usePipelineStore.setState({ selectedNodeId: 'n1' });
      fireEvent.keyDown(window, { key: 'd', ctrlKey: true });
      const pipelineApi = (await import('../api/pipeline')).pipelineApi;
      await waitFor(() => expect(pipelineApi.duplicateNode).toHaveBeenCalledWith('n1', { x: 100, y: 100 }));
      usePipelineStore.setState({ selectedNodeId: null });
    });
  });
});
