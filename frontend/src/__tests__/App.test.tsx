import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { App } from '../App';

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
});
