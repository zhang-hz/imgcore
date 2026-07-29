import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import type { ReactNode } from 'react';

// vi.mock is hoisted above imports by vitest, so these mocks take effect
// before the component module is resolved.

vi.mock('@xyflow/react', () => ({
  ReactFlow: ({ children, onInit }: { children: ReactNode; onInit?: (instance: unknown) => void }) => {
    if (onInit) {
      setTimeout(() => onInit({
        screenToFlowPosition: (pos: { x: number; y: number }) => pos,
        zoomIn: vi.fn(),
        zoomOut: vi.fn(),
        fitView: vi.fn(),
      }), 0);
    }
    return <div data-testid="react-flow" className="react-flow">{children}</div>;
  },
  Background: () => null,
  Controls: () => null,
  MiniMap: () => null,
  useNodesState: () => [[], vi.fn(), vi.fn()],
  useEdgesState: () => [[], vi.fn(), vi.fn()],
}));

const mockAddOpNode = vi.fn();

const mockStoreState = {
  nodes: [],
  edges: [],
  addOpNode: mockAddOpNode,
  connectNodes: vi.fn(),
  selectNode: vi.fn(),
  moveNode: vi.fn(),
};

vi.mock('../../stores/usePipelineStore', () => ({
  usePipelineStore: (selector: (s: Record<string, unknown>) => unknown) => {
    return selector(mockStoreState);
  },
}));

import { PipelineEditor } from '../../components/pipeline/PipelineEditor';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('PipelineEditor', () => {
  beforeEach(() => {
    mockAddOpNode.mockClear();
  });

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
    const { usePipelineStore } = await vi.importActual('../../stores/usePipelineStore');
    const state = usePipelineStore.getState();
    expect(typeof state.undo).toBe('function');
    expect(typeof state.redo).toBe('function');
    expect(typeof state.pushUndo).toBe('function');
  });
});
