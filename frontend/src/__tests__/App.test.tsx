import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, cleanup, act } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { listen } from '@tauri-apps/api/event';
import { App } from '../App';
import { useAppStore } from '../stores/useAppStore';
import { useBatchStore } from '../stores/useBatchStore';
import { useLogStore } from '../stores/useLogStore';
import { usePluginStore } from '../stores/usePluginStore';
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

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('App', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    cleanup();
    useAppStore.setState(useAppStore.getInitialState());
    useBatchStore.setState(useBatchStore.getInitialState());
    usePluginStore.setState({
      plugins: [],
      filteredPlugins: [],
      searchQuery: '',
      selectedCategory: null,
      schemas: {},
    });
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
});
