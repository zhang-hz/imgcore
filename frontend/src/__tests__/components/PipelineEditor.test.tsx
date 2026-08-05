import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import type { ReactNode } from 'react';

// vi.mock is hoisted above imports by vitest, so these mocks take effect
// before the component module is resolved.

const mocks = vi.hoisted(() => ({
  setNodes: vi.fn(),
  setEdges: vi.fn(),
}));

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
  useNodesState: (initial: unknown[]) => [initial, mocks.setNodes, vi.fn()],
  useEdgesState: (initial: unknown[]) => [initial, mocks.setEdges, vi.fn()],
}));

const mockAddOpNode = vi.fn();

const mockStoreState: Record<string, unknown> = {
  nodes: [],
  edges: [],
  pipelineState: 'idle',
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
    mocks.setNodes.mockClear();
    mocks.setEdges.mockClear();
    mockStoreState.nodes = [];
    mockStoreState.edges = [];
    mockStoreState.pipelineState = 'idle';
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

  it('F03：store→ReactFlow 同步保留 selected 标志（toFlowNode 重建不丢选中高亮）', () => {
    mockStoreState.nodes = [{ id: 'n1', position: { x: 0, y: 0 }, data: {} }];
    withFluent(<PipelineEditor />);

    // store 变化触发的 sync effect 调用 setNodes(updater)——取出 updater 验证
    const setNodesCalls = mocks.setNodes.mock.calls;
    expect(setNodesCalls.length).toBeGreaterThanOrEqual(1);
    const updater = setNodesCalls[setNodesCalls.length - 1][0] as (prev: unknown[]) => unknown[];
    expect(typeof updater).toBe('function');

    // 上一帧节点带 selected=true（用户点击选中），store 更新后必须保留
    const prevNodes = [
      { id: 'n1', position: { x: 0, y: 0 }, selected: true, data: {} },
    ];
    const result = updater(prevNodes) as Array<{ id: string; selected?: boolean }>;
    expect(result).toHaveLength(1);
    expect(result[0].id).toBe('n1');
    expect(result[0].selected).toBe(true);
  });

  it('F31：执行期间（pipelineState=computing）所有边标 computing 数据源', () => {
    mockStoreState.edges = [{ id: 'e1', source: 'a', target: 'b' }];
    mockStoreState.pipelineState = 'computing';
    withFluent(<PipelineEditor />);

    const setEdgesCalls = mocks.setEdges.mock.calls;
    expect(setEdgesCalls.length).toBeGreaterThanOrEqual(1);
    const updater = setEdgesCalls[setEdgesCalls.length - 1][0] as (prev: unknown[]) => unknown[];
    const result = updater([]) as Array<{ id: string; data: { computing?: boolean } }>;
    expect(result[0].data.computing).toBe(true);
  });

  it('F31：执行结束（idle）后边 computing 标记复位', () => {
    mockStoreState.edges = [{ id: 'e1', source: 'a', target: 'b' }];
    mockStoreState.pipelineState = 'idle';
    withFluent(<PipelineEditor />);

    const setEdgesCalls = mocks.setEdges.mock.calls;
    const updater = setEdgesCalls[setEdgesCalls.length - 1][0] as (prev: unknown[]) => unknown[];
    const result = updater([]) as Array<{ id: string; data: { computing?: boolean } }>;
    expect(result[0].data.computing).toBe(false);
  });
});
