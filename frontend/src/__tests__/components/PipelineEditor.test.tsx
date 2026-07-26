import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { PipelineEditor } from '../../components/pipeline/PipelineEditor';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('PipelineEditor', () => {
  it('renders PipelineToolbar with PIPELINE title and action buttons', () => {
    withFluent(<PipelineEditor />);
    expect(screen.getByText('PIPELINE')).toBeInTheDocument();
    expect(screen.getByTitle('Undo (Ctrl+Z)')).toBeInTheDocument();
    expect(screen.getByTitle('Redo (Ctrl+Shift+Z)')).toBeInTheDocument();
  });

  it('renders ReactFlow canvas', () => {
    withFluent(<PipelineEditor />);
    const canvas = document.querySelector('.react-flow');
    expect(canvas).toBeInTheDocument();
  });

  it('exposes undo/redo in the pipeline store', async () => {
    const { usePipelineStore } = await import('../../stores/usePipelineStore');
    const state = usePipelineStore.getState();
    expect(typeof state.undo).toBe('function');
    expect(typeof state.redo).toBe('function');
    expect(typeof state.pushUndo).toBe('function');
  });
});
