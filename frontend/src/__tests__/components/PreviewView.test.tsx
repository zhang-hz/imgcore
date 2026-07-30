import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { PreviewView } from '../../components/preview/PreviewView';
import { useAppStore } from '../../stores/useAppStore';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('PreviewView', () => {
  beforeEach(() => {
    useAppStore.setState({ activeFileId: null });
  });

  it('renders toolbar', () => {
    withFluent(<PreviewView />);
    // Fluent Toolbar renders with role="toolbar"
    expect(screen.getByRole('toolbar')).toBeInTheDocument();
  });

  it('shows empty state when no file selected', () => {
    withFluent(<PreviewView />);
    expect(screen.getByText('Select an image to preview')).toBeInTheDocument();
  });

  it('zoom slider is visible', () => {
    useAppStore.setState({ activeFileId: 'test-id' });
    withFluent(<PreviewView />);
    // The zoom label shows the percentage (appears in both label and badge)
    const percentElements = screen.getAllByText('100%');
    expect(percentElements.length).toBeGreaterThanOrEqual(1);
    // Also verify the slider input is rendered
    expect(screen.getByRole('slider')).toBeInTheDocument();
  });
});
