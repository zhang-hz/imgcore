import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { FilmstripPanel } from '../../components/filmstrip/FilmstripPanel';
import { useAppStore } from '../../stores/useAppStore';
import type { FileEntry } from '../../types/image';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

const sampleFiles: FileEntry[] = [
  { id: '1', path: '/test/1.jpg', name: '1.jpg', size: 1024, mtime: 1000 },
  { id: '2', path: '/test/2.jpg', name: '2.jpg', size: 2048, mtime: 2000 },
];

describe('FilmstripPanel', () => {
  beforeEach(() => {
    useAppStore.setState({ files: [], library: [], selectedFileIds: new Set(), selectedFileId: null, backendStatus: 'connected' });
  });

  it('renders empty state when no images', () => {
    withFluent(<FilmstripPanel />);
    expect(screen.getByText('Import images to get started')).toBeInTheDocument();
  });

  it('renders FilmstripToolbar', () => {
    withFluent(<FilmstripPanel />);
    expect(screen.getByText('📂 Import')).toBeInTheDocument();
    expect(screen.getByText('Sort ▾')).toBeInTheDocument();
  });

  it('renders ImageCard grid when images are loaded', () => {
    useAppStore.setState({ files: sampleFiles, library: sampleFiles });
    withFluent(<FilmstripPanel />);
    expect(screen.getByText('1.jpg')).toBeInTheDocument();
    expect(screen.getByText('2.jpg')).toBeInTheDocument();
  });
});
