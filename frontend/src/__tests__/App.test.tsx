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
      schemas: new Map(),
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

  it('renders DevelopView by default', () => {
    withFluent(<App />);
    // PipelineEditor toolbar title
    expect(screen.getByText('PIPELINE')).toBeDefined();
  });

  it('renders LibraryView in library mode', () => {
    withFluent(<App />);
    act(() => { useAppStore.getState().setMode('library'); });
    // FilmstripPanel and GalleryGrid both show this text in empty state
    expect(screen.getAllByText('Import images to get started').length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText('Select an image to view details')).toBeDefined();
  });

  it('renders BatchView in batch mode', () => {
    withFluent(<App />);
    act(() => { useAppStore.getState().setMode('batch'); });
    expect(screen.getByText('No files in batch queue')).toBeDefined();
  });
});
