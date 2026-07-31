import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, cleanup, act } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { App } from '../App';
import { useAppStore } from '../stores/useAppStore';
import { useBatchStore } from '../stores/useBatchStore';
import { usePluginStore } from '../stores/usePluginStore';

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
});
