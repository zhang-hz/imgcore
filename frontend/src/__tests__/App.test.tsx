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
    expect(screen.getByText('imgcore')).toBeDefined();
  });

  it('renders the StatusBar with mode', () => {
    withFluent(<App />);
    // StatusBar shows mode and file count
    expect(screen.getByText('Mode: Edit')).toBeDefined();
    expect(screen.getByText('0 files')).toBeDefined();
  });

  it('renders EditLayout with empty states by default', () => {
    withFluent(<App />);
    // Filmstrip shows empty state when no files loaded
    expect(screen.getByText('No images loaded')).toBeDefined();
    // Preview shows empty state when no image selected
    expect(screen.getByText('Select an image to preview')).toBeDefined();
  });
});
